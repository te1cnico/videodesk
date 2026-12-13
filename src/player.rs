//! Reproducao: videos pelo Media Foundation do Windows (placa de video) e GIFs pelo WIC.

use std::ffi::c_void;

use windows::core::{implement, Interface, Result, BSTR, HRESULT, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::desktop::Surface;
use crate::gif::{is_gif, Gif, Painter};
use crate::logic::{place, Fit};
use crate::system::log;

/// Mensagem enviada a janela principal: wparam = evento, lparam = codigo de erro.
pub const WM_MEDIA_EVENT: u32 = 0x8000 + 2;

#[implement(IMFMediaEngineNotify)]
struct Notify {
    window: isize,
    generation: u32,
}

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _p1: usize, p2: u32) -> Result<()> {
        // Chamado em outra thread: apenas repassa para a thread principal.
        let packed = (self.generation as usize) << 16 | (event as usize & 0xFFFF);
        unsafe {
            let _ = PostMessageW(
                Some(HWND(self.window as *mut c_void)),
                WM_MEDIA_EVENT,
                WPARAM(packed),
                LPARAM(p2 as isize),
            );
        }
        Ok(())
    }
}

/// De onde vem a imagem.
enum Source {
    Video(IMFMediaEngine),
    Gif { gif: Gif, painter: Painter, paused: bool },
}

pub struct Player {
    source: Source,
    context: ID3D11DeviceContext,
    swapchain: IDXGISwapChain,
    backbuffer: ID3D11Texture2D,
    target: ID3D11RenderTargetView,
    device: ID3D11Device,
    /// Pede um novo desenho mesmo sem quadro novo (ajuste ou monitor mudou).
    dirty: bool,
    frames: u64,
    reported_error: bool,
    pub generation: u32,
}

unsafe fn create_device() -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
    let mut last = None;
    // WARP e o plano B para maquinas virtuais sem placa de video.
    for driver in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
        let mut device = None;
        let mut context = None;
        match D3D11CreateDevice(
            None, driver, HMODULE::default(), flags, None, D3D11_SDK_VERSION,
            Some(&mut device), None, Some(&mut context),
        ) {
            Ok(()) => {
                if let (Some(d), Some(c)) = (device, context) {
                    let mt: ID3D11Multithread = d.cast()?;
                    let _ = mt.SetMultithreadProtected(true);
                    log(if driver == D3D_DRIVER_TYPE_HARDWARE { "video: usando a placa de video" } else { "video: usando WARP (sem placa)" });
                    return Ok((d, c));
                }
            }
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or_else(|| E_FAIL.into()))
}

unsafe fn create_output(device: &ID3D11Device, surface: &Surface)
    -> Result<(IDXGISwapChain, ID3D11Texture2D, ID3D11RenderTargetView)>
{
    let factory: IDXGIFactory = device.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
    let desc = DXGI_SWAP_CHAIN_DESC {
        BufferDesc: DXGI_MODE_DESC {
            Width: surface.width,
            Height: surface.height,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            ..Default::default()
        },
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        OutputWindow: surface.canvas,
        Windowed: true.into(),
        // Modelo "flip": o compositor do Windows exibe o quadro diretamente.
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
        Flags: 0,
    };
    let mut swapchain = None;
    factory.CreateSwapChain(device, &desc, &mut swapchain).ok()?;
    let swapchain = swapchain.ok_or_else(|| windows::core::Error::from(E_FAIL))?;
    let backbuffer: ID3D11Texture2D = swapchain.GetBuffer(0)?;
    let mut target = None;
    device.CreateRenderTargetView(&backbuffer, None, Some(&mut target))?;
    let target = target.ok_or_else(|| windows::core::Error::from(E_FAIL))?;
    Ok((swapchain, backbuffer, target))
}

unsafe fn open_video(path: &str, device: &ID3D11Device, notify_window: HWND, generation: u32, muted: bool)
    -> Result<IMFMediaEngine>
{
    let mut token = 0u32;
    let mut manager = None;
    MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
    let manager = manager.ok_or_else(|| windows::core::Error::from(E_FAIL))?;
    manager.ResetDevice(device, token)?;

    let mut attributes = None;
    MFCreateAttributes(&mut attributes, 3)?;
    let attributes = attributes.ok_or_else(|| windows::core::Error::from(E_FAIL))?;
    let notify: IMFMediaEngineNotify = Notify { window: notify_window.0 as isize, generation }.into();
    attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
    attributes.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager)?;
    attributes.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;

    let factory: IMFMediaEngineClassFactory =
        CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
    let engine = factory.CreateInstance(0, &attributes)?;
    engine.SetMuted(muted)?;
    engine.SetLoop(true)?;
    engine.SetAutoPlay(true)?;

    // Abrir como fluxo de bytes aceita qualquer caminho (acentos, #, %, rede).
    let name = HSTRING::from(path);
    let stream = MFCreateFile(MF_ACCESSMODE_READ, MF_OPENMODE_FAIL_IF_NOT_EXIST, MF_FILEFLAGS_NONE, &name)?;
    let ex: IMFMediaEngineEx = engine.cast()?;
    ex.SetSourceFromByteStream(&stream, &BSTR::from(path))?;
    Ok(engine)
}

impl Player {
    pub fn open(path: &str, surface: &Surface, notify_window: HWND, generation: u32, muted: bool) -> Result<Player> {
        unsafe {
            let (device, context) = create_device()?;
            let (swapchain, backbuffer, target) = create_output(&device, surface)?;

            let source = if is_gif(path) {
                let gif = Gif::open(path)?;
                let painter = Painter::new(&backbuffer)?;
                log("gif: aberto");
                Source::Gif { gif, painter, paused: false }
            } else {
                Source::Video(open_video(path, &device, notify_window, generation, muted)?)
            };

            Ok(Player { source, context, swapchain, backbuffer, target, device, dirty: true, frames: 0, reported_error: false, generation })
        }
    }

    /// Recria a saida quando os monitores mudam ou o Explorer reinicia.
    pub fn attach(&mut self, surface: &Surface) -> Result<()> {
        unsafe {
            self.context.ClearState();
            let (swapchain, backbuffer, target) = create_output(&self.device, surface)?;
            if let Source::Gif { painter, .. } = &mut self.source {
                *painter = Painter::new(&backbuffer)?;
            }
            self.swapchain = swapchain;
            self.backbuffer = backbuffer;
            self.target = target;
            self.dirty = true;
            Ok(())
        }
    }

    /// Falso quando o Windows abre o arquivo mas nao consegue decodificar a imagem (so o som).
    pub fn has_video(&self) -> bool {
        match &self.source {
            Source::Video(engine) => unsafe { engine.HasVideo().as_bool() },
            Source::Gif { .. } => true,
        }
    }

    pub fn play(&mut self) {
        match &mut self.source {
            Source::Video(engine) => unsafe {
                let _ = engine.Play();
            },
            Source::Gif { gif, paused, .. } => {
                *paused = false;
                gif.resume();
            }
        }
    }

    pub fn pause(&mut self) {
        match &mut self.source {
            Source::Video(engine) => unsafe {
                let _ = engine.Pause();
            },
            Source::Gif { paused, .. } => *paused = true,
        }
    }

    /// Volume de 0 a 100.
    pub fn set_volume(&self, volume: u32) {
        if let Source::Video(engine) = &self.source {
            unsafe {
                let _ = engine.SetVolume(volume.min(100) as f64 / 100.0);
            }
        }
    }

    pub fn set_muted(&self, muted: bool) {
        if let Source::Video(engine) = &self.source {
            unsafe {
                let _ = engine.SetMuted(muted);
            }
        }
    }

    /// Forca o proximo desenho, mesmo que o quadro nao tenha mudado.
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Desenha o quadro atual em todos os monitores. Erro significa que o dispositivo se perdeu.
    pub fn render(&mut self, surface: &Surface, fit: Fit) -> Result<()> {
        let result = unsafe { self.try_render(surface, fit) };
        match result {
            Ok(()) => Ok(()),
            Err(e) => {
                if !self.reported_error {
                    log(&format!("erro ao desenhar 0x{:08X} {}", e.code().0, e.message()));
                    self.reported_error = true;
                }
                // Falhas passageiras sao ignoradas; so a perda da placa de video e repassada.
                if unsafe { self.device.GetDeviceRemovedReason() }.is_err() { Err(e) } else { Ok(()) }
            }
        }
    }

    unsafe fn try_render(&mut self, surface: &Surface, fit: Fit) -> Result<()> {
        let (width, height) = match &mut self.source {
            Source::Video(engine) => {
                // S_FALSE ("sem quadro novo") tambem conta como sucesso, por isso lemos o HRESULT.
                let mut pts = 0i64;
                let tick = (Interface::vtable(engine).OnVideoStreamTick)(engine.as_raw(), &mut pts);
                if tick != HRESULT(0) && !self.dirty {
                    return Ok(());
                }
                if (engine.GetReadyState() as i32) < MF_MEDIA_ENGINE_READY_HAVE_CURRENT_DATA.0 {
                    return Ok(());
                }
                let (mut vw, mut vh) = (0u32, 0u32);
                if engine.GetNativeVideoSize(Some(&mut vw), Some(&mut vh)).is_err() || vw == 0 {
                    return Ok(());
                }
                self.context.ClearRenderTargetView(&self.target, &[0.0, 0.0, 0.0, 1.0]);
                let border = MFARGB { rgbBlue: 0, rgbGreen: 0, rgbRed: 0, rgbAlpha: 255 };
                for monitor in &surface.monitors {
                    let (crop, dst) = place(fit, vw, vh, *monitor);
                    let src = MFVideoNormalizedRect { left: crop.left, top: crop.top, right: crop.right, bottom: crop.bottom };
                    let dst = RECT { left: dst.left, top: dst.top, right: dst.right, bottom: dst.bottom };
                    engine.TransferVideoFrame(&self.backbuffer, Some(&src), &dst, Some(&border))?;
                }
                (vw, vh)
            }
            Source::Gif { gif, painter, paused } => {
                // Pausado, so avanca se ainda nao mostrou nenhum quadro.
                let changed = if !*paused || self.frames == 0 { gif.advance()? } else { false };
                if !changed && !self.dirty {
                    return Ok(());
                }
                painter.draw(gif, surface, fit)?;
                gif.size()
            }
        };
        self.swapchain.Present(0, DXGI_PRESENT(0)).ok()?;
        self.dirty = false;
        self.frames += 1;
        if self.frames == 1 {
            log(&format!("primeiro quadro exibido, tamanho {width}x{height}"));
        }
        Ok(())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        unsafe {
            if let Source::Video(engine) = &self.source {
                let _ = engine.Shutdown();
            }
        }
    }
}
