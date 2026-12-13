//! Consulta o `versao.txt` da ultima versao publicada no GitHub.

use std::ffi::c_void;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::logic::valid_repo;

/// Enviada com `Box<String>` (conteudo do arquivo) em lparam.
pub const WM_UPDATE_INFO: u32 = 0x8000 + 4;

const HOST: PCWSTR = w!("github.com");

/// "dono/projeto", preenchido automaticamente quando o GitHub Actions compila.
pub fn repository() -> Option<&'static str> {
    option_env!("GITHUB_REPOSITORY").filter(|r| valid_repo(r))
}

unsafe fn download(path: &HSTRING) -> Option<String> {
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
    let open = |h: *mut c_void| (!h.is_null()).then(|| Handle(h));

    let session = open(WinHttpOpen(
        w!("VideoDesk"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0,
    ))?;
    WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 5000).ok()?;
    let connection = open(WinHttpConnect(session.0, HOST, 443, 0))?;
    let request = open(WinHttpOpenRequest(
        connection.0, w!("GET"), path, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE,
    ))?;
    WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
    WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;

    let mut status = 0u32;
    let mut size = 4u32;
    WinHttpQueryHeaders(
        request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(),
        Some(&mut status as *mut u32 as *mut c_void), &mut size, std::ptr::null_mut(),
    )
    .ok()?;
    if status != 200 {
        return None;
    }
    // O arquivo tem duas linhas; nunca le mais do que 4 KB.
    let mut body = vec![0u8; 4096];
    let mut total = 0usize;
    while total < body.len() {
        let mut read = 0u32;
        WinHttpReadData(request.0, body[total..].as_mut_ptr() as *mut c_void, (body.len() - total) as u32, &mut read).ok()?;
        if read == 0 {
            break;
        }
        total += read as usize;
    }
    Some(String::from_utf8_lossy(&body[..total]).into_owned())
}

/// Roda em segundo plano para nunca travar o video.
pub fn check(window: HWND) {
    let Some(repo) = repository() else { return };
    let path = format!("/{repo}/releases/latest/download/versao.txt");
    let window = window.0 as isize;
    std::thread::spawn(move || {
        let Some(text) = (unsafe { download(&HSTRING::from(path)) }) else { return };
        let data = Box::into_raw(Box::new(text));
        let posted = unsafe {
            PostMessageW(Some(HWND(window as *mut _)), WM_UPDATE_INFO, WPARAM(0), LPARAM(data as isize))
        };
        if posted.is_err() {
            // A janela ja fechou: libera a memoria aqui.
            drop(unsafe { Box::from_raw(data) });
        }
    });
}
