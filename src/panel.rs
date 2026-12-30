//! Janela principal: pinta o `Scene` do HUD com GDI e trata mouse, teclado e arrastar arquivos.

use std::cell::RefCell;

use windows_core::BOOL;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::IBindCtx;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::app;
use crate::hud::{self, Action, Align, Color, Draw, Model, Scene, Tab, HEIGHT, WIDTH};
use crate::i18n::{t, S};
use crate::logic::{is_media, Rect};
use crate::theme::Theme;

const CLASS: PCWSTR = w!("VideoDeskPanel");

#[derive(Default)]
struct State {
    window: isize,
    owner: isize,
    scale: i32, // milesimos
    model: Model,
    scene: Scene,
    tab: Tab,
    scroll: usize,
    copied: Option<Action>,
    focus: Option<usize>,
    dragging_volume: bool,
    thumb_path: String,
    thumb: isize,
    /// Barra de titulo escura (acompanha o tema).
    dark: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().map(|mut s| f(&mut s)))
}

fn handle(raw: isize) -> HWND {
    HWND(raw as *mut _)
}

pub fn current() -> Option<HWND> {
    with(|s| s.window).filter(|w| *w != 0).map(handle)
}

fn rgb(color: Color, theme: Theme) -> COLORREF {
    let c = color.rgb(theme);
    COLORREF((c >> 16) | (c & 0xFF00) | ((c & 0xFF) << 16))
}

/// Abre o painel direto numa aba.
pub fn show_tab(owner: HWND, tab: Tab) {
    show(owner);
    with(|s| {
        s.tab = tab;
        s.focus = None;
    });
    rebuild();
}

pub fn show(owner: HWND) {
    unsafe {
        if let Some(open) = current() {
            let _ = ShowWindow(open, SW_RESTORE);
            let _ = SetForegroundWindow(open);
            return;
        }
        let instance = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
        let class = WNDCLASSW {
            lpfnWndProc: Some(panel_proc),
            hInstance: instance.unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(instance, PCWSTR(1 as *const u16)).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);

        // Ajusta ao zoom do Windows e encolhe em telas pequenas.
        let mut work = RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let by_dpi = GetDpiForSystem() as i32 * 1000 / 96;
        let by_height = (work.bottom - work.top) * 920 / HEIGHT;
        let by_width = (work.right - work.left) * 960 / WIDTH;
        let scale = by_dpi.min(by_height).min(by_width).max(600);

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut frame = RECT { left: 0, top: 0, right: WIDTH * scale / 1000, bottom: HEIGHT * scale / 1000 };
        let _ = AdjustWindowRectEx(&mut frame, style, false, WINDOW_EX_STYLE(0));
        let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
        let x = work.left + (work.right - work.left - width) / 2;
        let y = work.top + (work.bottom - work.top - height) / 2;
        let Ok(window) = CreateWindowExW(
            WINDOW_EX_STYLE(0), CLASS, w!("VideoDesk"), style, x, y, width, height, None, None, instance, None,
        ) else {
            return;
        };
        // Barra de titulo escura, combinando com o painel (o tema claro a troca depois).
        titlebar(window, true);
        DragAcceptFiles(window, true);
        with(|s| {
            s.window = window.0 as isize;
            s.owner = owner.0 as isize;
            s.scale = scale;
            s.tab = Tab::Control;
            s.scroll = 0;
            s.focus = None;
            s.copied = None;
            s.model = Model::default();
            s.dark = true;
        });
        app::refresh_panel();
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetForegroundWindow(window);
    }
}

unsafe fn titlebar(window: HWND, dark: bool) {
    let value = BOOL::from(dark);
    let _ = DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, &value as *const _ as *const _, 4);
}

/// Redesenha somente se algo mudou. Chamado pelo programa principal.
pub fn update(mut model: Model) {
    let Some(Some((window, load, titlebar_change))) = with(|s| {
        if s.window == 0 {
            return None;
        }
        model.tab = s.tab;
        model.copied = s.copied;
        model.scroll = s.scroll;
        let load = (model.video != s.thumb_path).then(|| model.video.clone());
        if model == s.model && load.is_none() {
            return None;
        }
        s.scene = hud::build(&model);
        let dark = !model.theme.mode.is_light();
        let titlebar_change = (dark != s.dark).then_some(dark);
        if let Some(dark) = titlebar_change {
            s.dark = dark;
        }
        s.model = model;
        Some((s.window, load, titlebar_change))
    }) else {
        return;
    };
    // A barra de titulo muda fora do emprestimo: o Windows pode processar mensagens no meio.
    if let Some(dark) = titlebar_change {
        unsafe { titlebar(handle(window), dark) };
    }
    // A miniatura e lida fora do emprestimo: o Windows pode processar mensagens no meio.
    if let Some(path) = load {
        with(|s| s.thumb_path = path.clone());
        let bitmap = thumbnail(&path);
        with(|s| {
            if s.thumb != 0 {
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(s.thumb as *mut _));
                }
            }
            s.thumb = bitmap;
        });
    }
    unsafe {
        let _ = InvalidateRect(Some(handle(window)), None, false);
    }
}

/// Redesenha com o estado atual do proprio painel (aba, "copiado").
fn rebuild() {
    let window = with(|s| {
        s.model.tab = s.tab;
        s.model.copied = s.copied;
        s.model.scroll = s.scroll;
        s.scene = hud::build(&s.model);
        s.window
    });
    if let Some(window) = window {
        unsafe {
            let _ = InvalidateRect(Some(handle(window)), None, false);
        }
    }
}

/// Mesma miniatura que o Explorador de Arquivos mostra (funciona com MP4 e GIF).
fn thumbnail(path: &str) -> isize {
    if path.is_empty() {
        return 0;
    }
    unsafe {
        let name = HSTRING::from(path);
        let Ok(factory) = SHCreateItemFromParsingName::<_, _, IShellItemImageFactory>(&name, None::<&IBindCtx>) else {
            return 0;
        };
        factory
            .GetImage(SIZE { cx: 640, cy: 360 }, SIIGBF_BIGGERSIZEOK)
            .map(|b| b.0 as isize)
            .unwrap_or(0)
    }
}

unsafe fn paint(window: HWND) {
    let mut info = PAINTSTRUCT::default();
    let screen = BeginPaint(window, &mut info);
    with(|s| {
        let scale = s.scale;
        let th = s.scene.theme;
        let px = |v: i32| v * scale / 1000;
        let to_rect = |r: &Rect| RECT { left: px(r.left), top: px(r.top), right: px(r.right), bottom: px(r.bottom) };
        // Desenha numa imagem na memoria e copia de uma vez, sem piscar.
        let dc = CreateCompatibleDC(Some(screen));
        let buffer = CreateCompatibleBitmap(screen, px(WIDTH), px(HEIGHT));
        let old_buffer = SelectObject(dc, HGDIOBJ(buffer.0));
        SetBkMode(dc, TRANSPARENT);
        let brush = HBRUSH(GetStockObject(DC_BRUSH).0);
        let pen = GetStockObject(DC_PEN);
        SelectObject(dc, pen);

        for draw in &s.scene.draws {
            match draw {
                Draw::Fill(r, color) => {
                    SetDCBrushColor(dc, rgb(*color, th));
                    FillRect(dc, &to_rect(r), brush);
                }
                Draw::Line(x1, y1, x2, y2, color) => {
                    SetDCPenColor(dc, rgb(*color, th));
                    let _ = MoveToEx(dc, px(*x1), px(*y1), None);
                    let _ = LineTo(dc, px(*x2), px(*y2));
                }
                Draw::Text { r, text, size, color, align } => {
                    let font = CreateFontW(
                        -px(*size), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                        CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Bahnschrift"),
                    );
                    let old = SelectObject(dc, HGDIOBJ(font.0));
                    SetTextColor(dc, rgb(*color, th));
                    let side = match align {
                        Align::Left => DT_LEFT,
                        Align::Center => DT_CENTER,
                        Align::Right => DT_RIGHT,
                    };
                    let mut wide: Vec<u16> = text.encode_utf16().collect();
                    let mut area = to_rect(r);
                    DrawTextW(dc, &mut wide, &mut area, side | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
                    SelectObject(dc, old);
                    let _ = DeleteObject(HGDIOBJ(font.0));
                }
                Draw::Preview(r) => {
                    let area = to_rect(r);
                    SetDCBrushColor(dc, COLORREF(0));
                    FillRect(dc, &area, brush);
                    if s.thumb != 0 {
                        draw_thumbnail(dc, HBITMAP(s.thumb as *mut _), area);
                    }
                }
            }
        }
        // Contorno do item escolhido pelo teclado.
        if let Some((r, _)) = s.focus.and_then(|i| s.scene.hits.get(i)) {
            let mut area = to_rect(r);
            let _ = InflateRect(&mut area, 3, 3);
            SetDCBrushColor(dc, rgb(Color::White, th));
            FrameRect(dc, &area, brush);
        }
        let _ = BitBlt(screen, 0, 0, px(WIDTH), px(HEIGHT), Some(dc), 0, 0, SRCCOPY);
        SelectObject(dc, old_buffer);
        let _ = DeleteObject(HGDIOBJ(buffer.0));
        let _ = DeleteDC(dc);
    });
    let _ = EndPaint(window, &info);
}

unsafe fn draw_thumbnail(dc: HDC, bitmap: HBITMAP, area: RECT) {
    let mut info = BITMAP::default();
    if GetObjectW(HGDIOBJ(bitmap.0), size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as *mut _)) == 0 {
        return;
    }
    let (w, h) = (info.bmWidth.max(1), info.bmHeight.abs().max(1));
    let (aw, ah) = (area.right - area.left, area.bottom - area.top);
    // Mantem a proporcao dentro da moldura.
    let (dw, dh) = if w * ah > h * aw { (aw, h * aw / w) } else { (w * ah / h, ah) };
    let source = CreateCompatibleDC(Some(dc));
    let old = SelectObject(source, HGDIOBJ(bitmap.0));
    SetStretchBltMode(dc, HALFTONE);
    let _ = StretchBlt(
        dc, area.left + (aw - dw) / 2, area.top + (ah - dh) / 2, dw, dh, Some(source), 0, 0, w, h, SRCCOPY,
    );
    SelectObject(source, old);
    let _ = DeleteDC(source);
}

unsafe fn copy_text(window: HWND, text: &str) -> bool {
    if OpenClipboard(Some(window)).is_err() {
        return false;
    }
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let mut ok = false;
    if EmptyClipboard().is_ok() {
        if let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) {
            let target = GlobalLock(memory) as *mut u16;
            if !target.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
                let _ = GlobalUnlock(memory);
                // 13 = CF_UNICODETEXT. Depois de aceita, a memoria pertence ao Windows.
                ok = SetClipboardData(13, Some(HANDLE(memory.0))).is_ok();
            }
            if !ok {
                let _ = GlobalFree(Some(memory));
            }
        }
    }
    let _ = CloseClipboard();
    ok
}

/// Volume correspondente a posicao horizontal do mouse sobre a barra.
fn volume_at(x: i32) -> Option<u32> {
    with(|s| {
        let (r, _) = s.scene.hits.iter().find(|(_, a)| *a == Action::Volume)?;
        let design = x * 1000 / s.scale.max(1);
        Some(((design - r.left) * 100 / (r.right - r.left).max(1)).clamp(0, 100) as u32)
    })
    .flatten()
}

fn scroll_recents(up: bool) {
    with(|s| {
        let max = s.model.recents.len().saturating_sub(hud::VISIBLE_RECENTS);
        s.scroll = if up { s.scroll.min(max).saturating_sub(1) } else { (s.scroll + 1).min(max) };
        s.focus = None;
    });
    rebuild();
}

fn run(window: HWND, action: Action) {
    match action {
        Action::ShowTab(tab) => {
            with(|s| {
                s.tab = tab;
                s.focus = None;
                s.copied = None;
            });
            rebuild();
        }
        Action::CopyKey | Action::CopyCode => {
            let text = if action == Action::CopyKey { crate::author::PIX_KEY } else { crate::author::PIX_PAYLOAD };
            if unsafe { copy_text(window, text) } {
                with(|s| s.copied = Some(action));
                rebuild();
            }
        }
        Action::CopyPaypal => {
            if unsafe { copy_text(window, crate::author::PAYPAL_URL) } {
                with(|s| s.copied = Some(action));
                rebuild();
            }
        }
        Action::CopyEmail => {
            if unsafe { copy_text(window, crate::author::EMAIL) } {
                with(|s| s.copied = Some(action));
                rebuild();
            }
        }
        Action::Volume => {}
        Action::ScrollRecents(up) => scroll_recents(up),
        other => {
            // Os videos da pasta entram no topo: a lista volta ao inicio.
            if other == Action::PickFolder {
                with(|s| s.scroll = 0);
            }
            let owner = with(|s| s.owner).unwrap_or(0);
            app::perform(handle(owner), other);
        }
    }
}

unsafe extern "system" fn panel_proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let x = (lparam.0 & 0xFFFF) as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
    // Acao sob o ponto clicado.
    let hit = |x: i32, y: i32| {
        with(|s| {
            let (dx, dy) = (x * 1000 / s.scale.max(1), y * 1000 / s.scale.max(1));
            s.scene.hits.iter().find(|(r, _)| dx >= r.left && dx < r.right && dy >= r.top && dy < r.bottom).map(|h| h.1)
        })
        .flatten()
    };
    match msg {
        WM_PAINT => {
            paint(window);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_SETCURSOR if (lparam.0 & 0xFFFF) as u32 == HTCLIENT => {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = ScreenToClient(window, &mut p);
            let id = if hit(p.x, p.y).is_some() { IDC_HAND } else { IDC_ARROW };
            SetCursor(LoadCursorW(None, id).ok());
            LRESULT(1)
        }
        WM_LBUTTONDOWN => {
            if hit(x, y) == Some(Action::Volume) {
                with(|s| s.dragging_volume = true);
                SetCapture(window);
                if let Some(v) = volume_at(x) {
                    app::set_volume(v);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if with(|s| s.dragging_volume) == Some(true) {
                if let Some(v) = volume_at(x) {
                    app::set_volume(v);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if with(|s| std::mem::take(&mut s.dragging_volume)) == Some(true) {
                let _ = ReleaseCapture();
                app::save_settings();
            } else if let Some(action) = hit(x, y) {
                with(|s| s.focus = None);
                run(window, action);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if with(|s| s.tab == Tab::Control && !s.model.news) == Some(true) {
                scroll_recents(((wparam.0 >> 16) as u16 as i16) > 0);
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            with(|s| s.dragging_volume = false);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let key = VIRTUAL_KEY(wparam.0 as u16);
            let (count, focus) = with(|s| (s.scene.hits.len(), s.focus)).unwrap_or((0, None));
            let focused = || with(|s| s.focus.and_then(|i| s.scene.hits.get(i)).map(|h| h.1)).flatten();
            if key == VK_ESCAPE {
                // Com o cartao de novidades aberto, Esc so fecha o cartao.
                if with(|s| s.model.news) == Some(true) {
                    run(window, Action::NewsClose);
                } else {
                    let _ = DestroyWindow(window);
                }
            } else if key == VK_TAB && count > 0 {
                let back = GetKeyState(VK_SHIFT.0 as i32) < 0;
                let next = match focus {
                    None if back => count - 1,
                    None => 0,
                    Some(i) => (i + if back { count - 1 } else { 1 }) % count,
                };
                with(|s| s.focus = Some(next));
                rebuild();
            } else if key == VK_RETURN || key == VK_SPACE {
                if let Some(action) = focused() {
                    run(window, action);
                }
            } else if (key == VK_LEFT || key == VK_RIGHT) && focused() == Some(Action::Volume) {
                let volume = with(|s| s.model.volume).unwrap_or(0) as i32;
                let step = if key == VK_LEFT { -5 } else { 5 };
                app::set_volume((volume + step).clamp(0, 100) as u32);
                app::save_settings();
            }
            LRESULT(0)
        }
        WM_DROPFILES => {
            let drop = HDROP(wparam.0 as *mut _);
            let mut buffer = vec![0u16; 32768];
            let len = DragQueryFileW(drop, 0, Some(&mut buffer)) as usize;
            DragFinish(drop);
            let path = String::from_utf16_lossy(&buffer[..len.min(buffer.len())]);
            if is_media(&path) {
                app::load(path);
            } else {
                let lang = with(|s| s.model.lang).unwrap_or_default();
                app::message_box(t(lang, S::ErrNotAccepted));
            }
            LRESULT(0)
        }
        // Arrastar a janela abre um laco proprio: o video continua por um temporizador.
        WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE => {
            let owner = with(|s| s.owner).unwrap_or(0);
            let _ = PostMessageW(
                Some(handle(owner)), app::WM_MODAL_LOOP,
                WPARAM((msg == WM_ENTERSIZEMOVE) as usize), LPARAM(0),
            );
            LRESULT(0)
        }
        WM_DESTROY => {
            with(|s| {
                if s.thumb != 0 {
                    let _ = DeleteObject(HGDIOBJ(s.thumb as *mut _));
                }
                *s = State::default();
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(window, msg, wparam, lparam),
    }
}
