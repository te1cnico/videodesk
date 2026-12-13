//! Encaixa a nossa janela atras dos icones da area de trabalho.

use std::sync::atomic::{AtomicU32, Ordering};

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::BOOL;

use crate::logic::Rect;
use crate::system::log;

/// Janela do video: `host` fica presa ao Explorer e `canvas` recebe o desenho.
pub struct Surface {
    pub host: HWND,
    pub canvas: HWND,
    parent: HWND,
    pub width: u32,
    pub height: u32,
    /// Retangulos dos monitores, relativos ao canto da janela.
    pub monitors: Vec<Rect>,
}

const CLASS: windows::core::PCWSTR = w!("VideoDeskSurface");

unsafe extern "system" fn surface_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let _ = ValidateRect(Some(h), None);
            LRESULT(0)
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}

pub fn register_class() {
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(surface_proc),
            hInstance: GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
    }
}

/// Descobre onde prender a janela. Retorna (pai, janela de icones, WorkerW do papel de parede).
unsafe fn find_layer() -> Option<(HWND, Option<HWND>, Option<HWND>)> {
    let Ok(progman) = FindWindowW(w!("Progman"), None) else {
        log("area de trabalho: Progman nao encontrado");
        return None;
    };
    // Pede ao Explorer para criar a camada WorkerW (mensagem 0x052C).
    let mut result = 0usize;
    // Duas variantes: nenhuma delas funciona em todas as versoes do Windows.
    SendMessageTimeoutW(progman, 0x052C, WPARAM(0), LPARAM(0), SMTO_NORMAL, 1000, Some(&mut result));
    SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, Some(&mut result));

    let ex = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32;
    log(&format!("area de trabalho: Progman={progman:?} estilo=0x{ex:08X}"));
    if ex & WS_EX_NOREDIRECTIONBITMAP.0 != 0 {
        // Windows 11 24H2 ou mais novo: icones e papel de parede sao filhos do Progman.
        let icons = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None).ok();
        let wallpaper = FindWindowExW(Some(progman), None, w!("WorkerW"), None).ok();
        if icons.is_some() {
            log(&format!("layout novo (24H2+): icones={icons:?} papel={wallpaper:?}"));
            return Some((progman, icons, wallpaper));
        }
        // Logo apos o login os icones podem nao existir ainda: tentar de novo em vez de
        // prender o video no lugar errado.
        // A espera tem limite (cerca de 15 s); depois disso segue pelo metodo classico.
        static WAITS: AtomicU32 = AtomicU32::new(0);
        if WAITS.fetch_add(1, Ordering::Relaxed) < 30 {
            log("layout novo: icones ainda nao criados, aguardando");
            return None;
        }
    }

    // Windows 10 e Windows 11 ate 23H2: a WorkerW fica logo depois da janela dos icones.
    unsafe extern "system" fn find_worker(top: HWND, l: LPARAM) -> BOOL {
        if FindWindowExW(Some(top), None, w!("SHELLDLL_DefView"), None).is_ok() {
            if let Ok(worker) = FindWindowExW(None, Some(top), w!("WorkerW"), None) {
                *(l.0 as *mut HWND) = worker;
                return FALSE;
            }
        }
        TRUE
    }
    let mut worker = HWND::default();
    let _ = EnumWindows(Some(find_worker), LPARAM(&mut worker as *mut HWND as isize));
    if worker.is_invalid() {
        // Algumas versoes guardam a WorkerW dentro do Progman.
        worker = FindWindowExW(Some(progman), None, w!("WorkerW"), None).ok()?;
    }
    log(&format!("layout classico: WorkerW={worker:?}"));
    Some((worker, None, None))
}

unsafe extern "system" fn collect_monitor(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if GetMonitorInfoW(m, &mut info).as_bool() {
        (*(l.0 as *mut Vec<RECT>)).push(info.rcMonitor);
    }
    TRUE
}

fn monitor_rects() -> Vec<RECT> {
    let mut list: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(collect_monitor), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

impl Surface {
    pub fn create() -> Option<Surface> {
        unsafe {
            let (parent, icons, wallpaper) = find_layer()?;
            let screens = monitor_rects();
            if screens.is_empty() {
                return None;
            }
            let left = screens.iter().map(|r| r.left).min()?;
            let top = screens.iter().map(|r| r.top).min()?;
            let right = screens.iter().map(|r| r.right).max()?;
            let bottom = screens.iter().map(|r| r.bottom).max()?;
            let (width, height) = (right - left, bottom - top);

            let instance = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
            let host = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS, w!(""), WS_POPUP, left, top, width, height,
                None, None, instance, None,
            )
            .ok()?;
            let _ = SetLayeredWindowAttributes(host, COLORREF(0), 255, LWA_ALPHA);
            // Uma janela popup precisa virar filha antes de trocar de pai.
            SetWindowLongPtrW(host, GWL_STYLE, (WS_CHILD | WS_DISABLED).0 as isize);
            // Confere o resultado real, pois o retorno do SetParent pode ser nulo mesmo no sucesso.
            let _ = SetParent(host, Some(parent));
            if GetParent(host).ok() != Some(parent) {
                log("janela: SetParent FALHOU");
                let _ = DestroyWindow(host);
                return None;
            }

            let mut origin = [POINT { x: left, y: top }];
            MapWindowPoints(None, Some(parent), &mut origin);
            let _ = SetWindowPos(
                host, icons.or(Some(HWND_TOP)), origin[0].x, origin[0].y, width, height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            // No 24H2 o papel de parede original precisa ficar abaixo do video.
            if let Some(wp) = wallpaper {
                let _ = SetWindowPos(wp, Some(host), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }

            let canvas = match CreateWindowExW(
                WINDOW_EX_STYLE(0), CLASS, w!(""), WS_CHILD | WS_VISIBLE | WS_DISABLED,
                0, 0, width, height, Some(host), None, instance, None,
            ) {
                Ok(c) => c,
                Err(_) => {
                    let _ = DestroyWindow(host);
                    return None;
                }
            };

            // O Explorer pode manter uma "foto" antiga sobre o video; reexibir os icones a descarta.
            if let Some(view) = icons {
                let _ = ShowWindow(view, SW_HIDE);
                let _ = ShowWindow(view, SW_SHOWNOACTIVATE);
            }
            describe(parent, host);

            let monitors = screens
                .iter()
                .map(|r| Rect { left: r.left - left, top: r.top - top, right: r.right - left, bottom: r.bottom - top })
                .collect();
            Some(Surface { host, canvas, parent, width: width as u32, height: height as u32, monitors })
        }
    }

    /// Falso quando o Explorer reiniciou e levou a janela junto.
    pub fn alive(&self) -> bool {
        unsafe {
            IsWindow(Some(self.canvas)).as_bool()
                && IsWindow(Some(self.parent)).as_bool()
                && GetParent(self.host).map(|p| p == self.parent).unwrap_or(false)
        }
    }
}

/// Registra a ordem das janelas dentro da area de trabalho (de cima para baixo).
unsafe fn describe(parent: HWND, host: HWND) {
    let mut r = RECT::default();
    let _ = GetWindowRect(host, &mut r);
    log(&format!(
        "janela: host={host:?} visivel={} area=({},{})-({},{}) monitores={}",
        IsWindowVisible(host).as_bool(), r.left, r.top, r.right, r.bottom, monitor_rects().len()
    ));
    let mut child = GetWindow(parent, GW_CHILD).ok();
    for _ in 0..12 {
        let Some(h) = child else { break };
        let mut class = [0u16; 64];
        let len = GetClassNameW(h, &mut class).max(0) as usize;
        log(&format!(
            "  filho: {h:?} {} visivel={}",
            String::from_utf16_lossy(&class[..len]), IsWindowVisible(h).as_bool()
        ));
        child = GetWindow(h, GW_HWNDNEXT).ok();
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if IsWindow(Some(self.host)).as_bool() {
                let _ = DestroyWindow(self.host);
                // Revela o papel de parede original sem alterar nenhuma configuracao.
                let _ = RedrawWindow(
                    Some(self.parent), None, None,
                    RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
                );
            }
        }
    }
}

/// Verdadeiro quando todos os monitores estao cobertos por janelas maximizadas ou em tela cheia.
pub fn desktop_is_covered() -> bool {
    struct State {
        monitors: Vec<RECT>,
        covered: Vec<bool>,
    }

    unsafe extern "system" fn visit(h: HWND, l: LPARAM) -> BOOL {
        let state = &mut *(l.0 as *mut State);
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return TRUE;
        }
        // Ignora overlays transparentes e janelas auxiliares.
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if ex & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 {
            return TRUE;
        }
        // Ignora janelas escondidas em outra area de trabalho virtual.
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4);
        if cloaked != 0 {
            return TRUE;
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(h, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..len]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return TRUE;
        }
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r).is_err() {
            return TRUE;
        }
        let zoomed = IsZoomed(h).as_bool();
        let on = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
        for (i, m) in state.monitors.iter().enumerate() {
            let full = r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
            let center = POINT { x: (m.left + m.right) / 2, y: (m.top + m.bottom) / 2 };
            if full || (zoomed && MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST) == on) {
                state.covered[i] = true;
            }
        }
        TRUE
    }

    let monitors = monitor_rects();
    let mut state = State { covered: vec![false; monitors.len()], monitors };
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM(&mut state as *mut State as isize));
    }
    !state.covered.is_empty() && state.covered.iter().all(|c| *c)
}
