//! GIF animado: o Windows (WIC) le cada quadro e o Direct2D desenha na tela.

use std::time::{Duration, Instant};

use windows::core::{Error, Interface, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{E_FAIL, GENERIC_READ};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::*;

use crate::desktop::Surface;
use crate::logic::{self, place, Area, Fit};

/// Limite de seguranca para o tamanho da imagem (8K).
const MAX_PIXELS: u64 = 7680 * 4320;

pub struct Gif {
    factory: IWICImagingFactory,
    decoder: IWICBitmapDecoder,
    count: u32,
    next: u32,
    width: u32,
    height: u32,
    canvas: Vec<u8>,
    /// Como desfazer o quadro anterior antes de desenhar o proximo.
    dispose: (u16, Area),
    previous: Vec<u8>,
    due: Instant,
}

/// Destino do Direct2D ligado a imagem de fundo da janela.
pub struct Painter {
    target: ID2D1RenderTarget,
    bitmap: Option<ID2D1Bitmap>,
}

unsafe fn number(reader: &IWICMetadataQueryReader, name: &str) -> Option<u16> {
    let name = HSTRING::from(name);
    let mut value = PROPVARIANT::default();
    reader.GetMetadataByName(PCWSTR(name.as_ptr()), &mut value).ok()?;
    let inner = &value.Anonymous.Anonymous;
    // 17 = VT_UI1, 18 = VT_UI2
    match inner.vt.0 {
        17 => Some(inner.Anonymous.bVal as u16),
        18 => Some(inner.Anonymous.uiVal),
        _ => None,
    }
}

/// Confere a assinatura do arquivo, para nao depender da extensao.
pub fn is_gif(path: &str) -> bool {
    use std::io::Read;
    let mut head = [0u8; 4];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == b"GIF8"
}

impl Gif {
    pub fn open(path: &str) -> Result<Gif> {
        unsafe {
            let factory: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let decoder = factory.CreateDecoderFromFilename(
                &HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand,
            )?;
            let count = decoder.GetFrameCount()?;
            let info = decoder.GetMetadataQueryReader()?;
            let width = number(&info, "/logscrdesc/Width").unwrap_or(0) as u32;
            let height = number(&info, "/logscrdesc/Height").unwrap_or(0) as u32;
            if count == 0 || width == 0 || height == 0 || width as u64 * height as u64 > MAX_PIXELS {
                return Err(Error::new(E_FAIL, "GIF vazio ou grande demais"));
            }
            Ok(Gif {
                factory,
                decoder,
                count,
                next: 0,
                width,
                height,
                canvas: [0u8, 0, 0, 255].repeat((width * height) as usize),
                dispose: (0, Area { x: 0, y: 0, w: 0, h: 0 }),
                previous: Vec::new(),
                due: Instant::now(),
            })
        }
    }

    /// Recomeca a contagem de tempo depois de uma pausa.
    pub fn resume(&mut self) {
        self.due = Instant::now();
    }

    /// Avanca quando chegou a hora. Verdadeiro se a imagem mudou.
    pub fn advance(&mut self) -> Result<bool> {
        if Instant::now() < self.due || (self.count == 1 && self.next == 1) {
            return Ok(false);
        }
        unsafe {
            if self.next >= self.count {
                self.next = 0;
                self.canvas.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[0, 0, 0, 255]));
                self.dispose.0 = 0;
            }
            match self.dispose {
                (2, area) => logic::clear(&mut self.canvas, self.width, self.height, area),
                (3, _) if self.previous.len() == self.canvas.len() => self.canvas.copy_from_slice(&self.previous),
                _ => {}
            }

            let frame = self.decoder.GetFrame(self.next)?;
            let info = frame.GetMetadataQueryReader()?;
            let (mut w, mut h) = (0u32, 0u32);
            frame.GetSize(&mut w, &mut h)?;
            if w as u64 * h as u64 > MAX_PIXELS {
                return Err(Error::new(E_FAIL, "quadro grande demais"));
            }
            let area = Area {
                x: number(&info, "/imgdesc/Left").unwrap_or(0) as u32,
                y: number(&info, "/imgdesc/Top").unwrap_or(0) as u32,
                w,
                h,
            };
            let disposal = number(&info, "/grctlext/Disposal").unwrap_or(0);
            if disposal == 3 {
                self.previous.clone_from(&self.canvas);
            }

            let converter = self.factory.CreateFormatConverter()?;
            converter.Initialize(
                &frame, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0,
                WICBitmapPaletteTypeCustom,
            )?;
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            converter.CopyPixels(std::ptr::null(), w * 4, &mut pixels)?;
            logic::blit(&mut self.canvas, self.width, self.height, &pixels, area);

            self.dispose = (disposal, area);
            let wait = logic::gif_delay_ms(number(&info, "/grctlext/Delay").unwrap_or(0));
            self.due = Instant::now() + Duration::from_millis(wait);
            self.next += 1;
        }
        Ok(true)
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Painter {
    pub fn new(backbuffer: &ID3D11Texture2D) -> Result<Painter> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let properties = D2D1_RENDER_TARGET_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                // 96 = uma unidade por pixel, sem aplicar o zoom do Windows duas vezes.
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            let surface: IDXGISurface = backbuffer.cast()?;
            let target = factory.CreateDxgiSurfaceRenderTarget(&surface, &properties)?;
            Ok(Painter { target, bitmap: None })
        }
    }

    pub fn draw(&mut self, gif: &Gif, surface: &Surface, fit: Fit) -> Result<()> {
        unsafe {
            let (width, height) = gif.size();
            if self.bitmap.is_none() {
                let properties = D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_IGNORE,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                };
                self.bitmap = Some(self.target.CreateBitmap(
                    D2D_SIZE_U { width, height }, None, 0, &properties,
                )?);
            }
            let bitmap = self.bitmap.as_ref().ok_or_else(|| Error::from(E_FAIL))?;
            bitmap.CopyFromMemory(None, gif.canvas.as_ptr() as *const _, width * 4)?;

            self.target.BeginDraw();
            self.target.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }));
            for monitor in &surface.monitors {
                let (crop, dst) = place(fit, width, height, *monitor);
                let src = D2D_RECT_F {
                    left: crop.left * width as f32,
                    top: crop.top * height as f32,
                    right: crop.right * width as f32,
                    bottom: crop.bottom * height as f32,
                };
                let dst = D2D_RECT_F {
                    left: dst.left as f32,
                    top: dst.top as f32,
                    right: dst.right as f32,
                    bottom: dst.bottom as f32,
                };
                self.target.DrawBitmap(bitmap, Some(&dst), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&src));
            }
            self.target.EndDraw(None, None)
        }
    }
}
