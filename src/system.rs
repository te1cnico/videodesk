//! Configuracao em disco, inicio com o Windows, bateria e janela de escolher arquivo.

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Controls::Dialogs::*;

use crate::author::EMAIL;
use crate::logic::{encode_url, is_media, task_xml, Config};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_NAME: PCWSTR = w!("VideoDesk");

fn config_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("VideoDesk").join("config.txt"))
}

pub fn load_config() -> Config {
    config_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| Config::parse(&t))
        .unwrap_or_default()
}

pub fn save_config(config: &Config) {
    if let Some(path) = config_path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, config.serialize());
    }
}

fn task_name() -> String {
    format!("VideoDesk ({})", std::env::var("USERNAME").unwrap_or_default())
}

fn schtasks(args: &[&str]) -> bool {
    // 0x08000000 = CREATE_NO_WINDOW: nao pisca janela preta.
    std::process::Command::new("schtasks.exe")
        .args(args)
        .creation_flags(0x0800_0000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn run_key_enabled() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None) == ERROR_SUCCESS
    }
}

/// Tarefa "ao fazer logon": o Windows a executa na hora, sem a espera dos programas de inicializacao.
fn create_task() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let user = format!(
        "{}\\{}",
        std::env::var("USERDOMAIN").unwrap_or_default(),
        std::env::var("USERNAME").unwrap_or_default()
    );
    let xml = task_xml(&user, &exe.to_string_lossy());
    let file = std::env::temp_dir().join("videodesk-tarefa.xml");
    // O schtasks espera o arquivo em UTF-16.
    let bytes: Vec<u8> = std::iter::once(0xFEFF).chain(xml.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    if std::fs::write(&file, bytes).is_err() {
        return false;
    }
    let ok = schtasks(&["/Create", "/F", "/TN", &task_name(), "/XML", &file.to_string_lossy()]);
    let _ = std::fs::remove_file(file);
    ok
}

fn remove_run_key() {
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME);
    }
}

fn set_run_key() {
    let Ok(exe) = std::env::current_exe() else { return };
    let value: Vec<u16> = format!("\"{}\" --auto", exe.display()).encode_utf16().chain([0]).collect();
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0,
            Some(value.as_ptr() as *const _), (value.len() * 2) as u32,
        );
    }
}

pub fn autostart_enabled() -> bool {
    run_key_enabled() || schtasks(&["/Query", "/TN", &task_name()])
}

pub fn set_autostart(on: bool) {
    if !on {
        remove_run_key();
        schtasks(&["/Delete", "/F", "/TN", &task_name()]);
    } else if create_task() {
        remove_run_key();
        log("inicio com o Windows: tarefa de logon criada");
    } else {
        // Plano B se o computador bloquear o Agendador de Tarefas.
        set_run_key();
        log("inicio com o Windows: usando o registro (Agendador recusou)");
    }
}

pub fn current_exe() -> String {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Videos e GIFs de uma pasta, em ordem alfabetica.
pub fn list_media(folder: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut files: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path().to_string_lossy().into_owned())
        .filter(|p| is_media(p))
        .collect();
    files.sort_by_key(|p| p.to_lowercase());
    files
}

pub fn open_url(url: &str) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL);
    }
}

pub fn open_log() {
    if let Some(path) = log_path() {
        let argument = HSTRING::from(format!("\"{}\"", path.display()));
        unsafe {
            ShellExecuteW(None, w!("open"), w!("notepad.exe"), &argument, None, SW_SHOWNORMAL);
        }
    }
}

fn message_parts() -> (String, String) {
    let subject = format!("VideoDesk {} - bug ou sugest\u{e3}o", env!("CARGO_PKG_VERSION"));
    let body = format!(
        "Escreva aqui o problema ou a ideia:\r\n\r\n\r\nVers\u{e3}o: {}\r\nWindows build: {}\r\n",
        env!("CARGO_PKG_VERSION"),
        windows_build()
    );
    (encode_url(&subject), encode_url(&body))
}

pub fn open_gmail() {
    let (subject, body) = message_parts();
    open_url(&format!("https://mail.google.com/mail/?view=cm&fs=1&to={EMAIL}&su={subject}&body={body}"));
}

pub fn open_mail_app() {
    let (subject, body) = message_parts();
    open_url(&format!("mailto:{EMAIL}?subject={subject}&body={body}"));
}

/// Janela do Windows para escolher uma pasta.
pub fn pick_folder(owner: HWND) -> Option<String> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let options = dialog.GetOptions().ok()?;
        dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        dialog.SetTitle(w!("Pasta com os vídeos da troca automática")).ok()?;
        dialog.Show(Some(owner)).ok()?;
        let name = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let folder = name.to_string().ok();
        CoTaskMemFree(Some(name.0 as *const _));
        folder
    }
}

pub fn on_battery() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status).is_ok() && status.ACLineStatus == 0 }
}

pub fn pick_video(owner: HWND) -> Option<String> {
    let filter: HSTRING = HSTRING::from(
        "Vídeos e GIFs (mp4, gif, m4v, mov, wmv, avi, mkv, webm)\0*.mp4;*.gif;*.m4v;*.mov;*.wmv;*.avi;*.mkv;*.webm\0Todos os arquivos\0*.*\0\0",
    );
    let mut file = vec![0u16; 32768];
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrTitle: w!("Escolha o vídeo da área de trabalho"),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut dialog) }.as_bool() {
        return None;
    }
    let len = file.iter().position(|&c| c == 0)?;
    Some(String::from_utf16_lossy(&file[..len]))
}

static LOG_LINES: AtomicU32 = AtomicU32::new(0);

pub fn log_path() -> Option<PathBuf> {
    Some(config_path()?.with_file_name("diagnostico.txt"))
}

/// Comeca um diagnostico novo a cada abertura do programa.
pub fn start_log() {
    if let Some(path) = log_path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, "");
    }
    log(&format!("VideoDesk {} | Windows build {}", env!("CARGO_PKG_VERSION"), windows_build()));
}

/// Acrescenta uma linha (com limite, para o arquivo nunca crescer sem fim).
pub fn log(line: &str) {
    if LOG_LINES.fetch_add(1, Ordering::Relaxed) >= 600 {
        return;
    }
    let Some(path) = log_path() else { return };
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[{:.1}s] {line}\r", unsafe { GetTickCount64() } as f64 / 1000.0);
    }
}

fn windows_build() -> String {
    let mut buffer = [0u16; 32];
    let mut size = (buffer.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
            w!("CurrentBuild"),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return "desconhecido".into();
    }
    String::from_utf16_lossy(&buffer).trim_end_matches('\0').to_string()
}
