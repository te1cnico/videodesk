//! Janela oculta de controle, icone na bandeja, regras de pausa e laco principal.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::{w, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::author::{BUNDLED_VIDEOS, CREATOR_GITHUB, JARVIS_URL, PAYPAL_URL, LIGUEPC_URL};
use crate::desktop::{self, Surface};
use crate::hud::{Action, Model, Tab};
use crate::i18n::{fmt, t, Lang, S};
use crate::logic::{self, Config, Pause};
use crate::theme::Theme;
use crate::panel;
use crate::player::{Player, WM_MEDIA_EVENT};
use crate::system;
use crate::update::{self, WM_UPDATE_INFO};

static TRAY_OK: AtomicBool = AtomicBool::new(false);

const WM_TRAY: u32 = WM_APP + 1;
/// Outra janela do programa entrou (1) ou saiu (0) de um laco de mensagens proprio.
pub const WM_MODAL_LOOP: u32 = WM_APP + 3;
const WM_SHOW_PANEL: u32 = WM_APP + 5;
const CONTROL_CLASS: PCWSTR = w!("VideoDeskControl");
const COPY_OPEN: usize = 0x5644;
const TIMER_WATCH: usize = 1;
const TIMER_MODAL: usize = 2;
const MOTIONBGS_URL: &str = "https://motionbgs.com";
/// O temporizador de verificacao dispara duas vezes por segundo.
const TICKS_PER_MINUTE: u32 = 120;

const ID_PANEL: usize = 9;
const ID_OPEN: usize = 10;
const ID_PAUSE: usize = 11;
const ID_SOUND: usize = 12;
const ID_NEXT: usize = 13;
const ID_CONTACT: usize = 14;
/// Clique no aviso que aparece perto do relogio (WM_USER + 5).
const NIN_BALLOON_CLICK: u32 = 0x405;
// Confere atualizacoes a cada 6 horas (antes: 1 vez por dia) e tambem ao abrir o painel.
const TICKS_PER_DAY: u32 = TICKS_PER_MINUTE * 60 * 6;
/// Intervalo minimo entre duas conferencias disparadas ao abrir o painel.
const MIN_CHECK_GAP_MS: u64 = 10 * 60 * 1000;
static LAST_CHECK_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Ao abrir o painel confere se saiu versao nova (no maximo a cada 10 minutos).
unsafe fn check_on_open(window: HWND) {
    let now = GetTickCount64();
    let last = LAST_CHECK_MS.load(Ordering::Relaxed);
    if last != 0 && now.saturating_sub(last) < MIN_CHECK_GAP_MS {
        return;
    }
    if with_app(|a| a.config.check_updates) == Some(true) {
        LAST_CHECK_MS.store(now, Ordering::Relaxed);
        update::check(window);
    }
}
const ID_LOG: usize = 21;
const ID_EXIT: usize = 20;

/// Versao deste programa; o cartao de novidades aparece uma vez por versao.
const VERSION: &str = env!("CARGO_PKG_VERSION");

struct App {
    window: HWND,
    config: Config,
    /// Idioma em uso (escolhido ou o do Windows).
    lang: Lang,
    // A ordem importa: o player e destruido antes da janela.
    player: Option<Player>,
    surface: Option<Surface>,
    generation: u32,
    user_paused: bool,
    locked: bool,
    display_off: bool,
    playing: bool,
    reason: Option<Pause>,
    /// O video precisa ser (re)aberto: Explorer ainda nao pronto ou placa de video reiniciada.
    pending: bool,
    taskbar_created: u32,
    autostart: bool,
    rotate: logic::RotateClock,
    new_version: Option<(String, String)>,
    update_ticks: u32,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static TIP: RefCell<String> = RefCell::new(String::from("VideoDesk - por Ezequiel Schuster"));
}

/// Executa `f` no estado global. Ignora chamadas reentrantes (caixas de dialogo abertas).
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

/// Idioma atual, para as mensagens que nascem fora do estado do programa.
fn current_lang() -> Lang {
    with_app(|a| a.lang).unwrap_or_else(system::system_language)
}

pub fn message_box(text: &str) {
    unsafe {
        MessageBoxW(None, &HSTRING::from(text), w!("VideoDesk"), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND);
    }
}

impl App {
    /// Fecha o video e devolve o papel de parede original.
    fn close_video(&mut self) {
        self.player = None;
        self.surface = None;
        self.playing = false;
        self.pending = false;
    }

    fn open_video(&mut self) -> Result<(), String> {
        self.player = None;
        self.playing = false;
        self.pending = false;
        if self.config.video.is_empty() {
            self.close_video();
            return Ok(());
        }
        if !std::path::Path::new(&self.config.video).is_file() {
            self.close_video();
            return Err(fmt(t(self.lang, S::ErrNotFound), &[&self.config.video]));
        }
        if !self.surface.as_ref().is_some_and(Surface::alive) {
            self.surface = None;
            self.surface = Surface::create();
        }
        // Sem Explorer ainda (logo apos o login): o temporizador tenta de novo.
        let Some(surface) = self.surface.as_ref() else {
            self.pending = true;
            return Ok(());
        };
        self.generation = self.generation.wrapping_add(1) & 0xFFFF;
        system::log(&format!("abrindo: {}", self.config.video));
        match Player::open(&self.config.video, surface, self.window, self.generation, self.config.muted) {
            Ok(p) => {
                p.set_volume(self.config.volume);
                self.player = Some(p);
                self.playing = true;
                self.update_state();
                Ok(())
            }
            Err(e) => {
                system::log(&format!("falha ao abrir: 0x{:08X} {}", e.code().0, e.message()));
                self.close_video();
                Err(fmt(t(self.lang, S::ErrOpen), &[&e.message()]))
            }
        }
    }

    /// Decide se o video deve estar rodando agora e guarda o motivo da pausa.
    fn update_state(&mut self) {
        // Sem video aberto nao ha o que pausar.
        let reason = if self.player.is_none() {
            None
        } else {
            logic::pause_reason(
                self.user_paused,
                self.locked,
                self.display_off,
                self.config.pause_battery && system::on_battery(),
                self.config.pause_covered && desktop::desktop_is_covered(),
            )
        };
        if reason != self.reason {
            self.reason = reason;
            self.refresh_tip();
        }
        let Some(player) = self.player.as_mut() else { return };
        let should_play = reason.is_none();
        if should_play != self.playing {
            if should_play {
                player.play();
            } else {
                player.pause();
            }
            self.playing = should_play;
        }
    }

    /// Dica do icone perto do relogio, no idioma atual.
    fn refresh_tip(&self) {
        let tip = match self.reason {
            Some(why) => fmt(t(self.lang, S::TipPaused), &[why.label(self.lang)]),
            None => t(self.lang, S::TipBy).to_string(),
        };
        TIP.with(|t| *t.borrow_mut() = tip);
        unsafe { tray(self.window, NIM_MODIFY) };
    }

    /// Reaplica tocar/pausar quando o motor termina de carregar (o autoplay pode ignorar a pausa).
    fn apply_state(&mut self) {
        if let Some(player) = self.player.as_mut() {
            if self.playing {
                player.play();
            } else {
                player.pause();
            }
            player.invalidate();
        }
    }

    /// Recria a janela (monitores mudaram ou o Explorer reiniciou).
    fn rebuild_surface(&mut self) {
        if self.player.is_none() && !self.pending {
            return;
        }
        self.surface = None;
        self.surface = Surface::create();
        if let (Some(surface), Some(player)) = (self.surface.as_ref(), self.player.as_mut()) {
            if player.attach(surface).is_err() {
                self.player = None;
                self.playing = false;
                self.pending = true;
            }
        }
    }

    /// Verificacao periodica. Devolve o proximo video quando chega a hora da troca automatica.
    fn watch(&mut self) -> Result<Option<String>, String> {
        if !self.surface.as_ref().is_some_and(Surface::alive) {
            self.rebuild_surface();
        }
        if self.pending && self.surface.is_some() {
            self.open_video()?;
        }
        self.update_state();
        {
            let now = unsafe { GetTickCount64() };
            let visible = self.reason.is_none();
            if self.rotate.tick(now, self.config.rotate_min, self.user_paused, visible) {
                return Ok(self.next_video());
            }
        }
        Ok(None)
    }

    fn next_video(&mut self) -> Option<String> {
        self.rotate.reset();
        let mut files = system::list_media(&self.config.folder);
        if files.is_empty() {
            files = self.config.recents.iter().filter(|p| std::path::Path::new(p).is_file()).cloned().collect();
        }
        logic::next_after(&files, &self.config.video)
            .filter(|next| !next.eq_ignore_ascii_case(&self.config.video))
            .cloned()
    }

    fn model(&self) -> Model {
        let c = &self.config;
        Model {
            version: VERSION.to_string(),
            lang: self.lang,
            lang_choice: c.lang,
            theme: c.theme,
            news: !c.news_off && c.news_seen != VERSION,
            news_enabled: !c.news_off,
            video: c.video.clone(),
            video_name: logic::file_name(&c.video).to_string(),
            paused: self.reason.map(|r| r.label(self.lang).to_string()),
            manual_pause: self.user_paused,
            muted: c.muted,
            volume: c.volume,
            fit: Some(c.fit),
            recents: c.recents.iter().map(|p| logic::file_name(p).to_string()).collect(),
            current_recent: c.recents.iter().position(|p| p.eq_ignore_ascii_case(&c.video)),
            folder_name: logic::file_name(c.folder.trim_end_matches('\\')).to_string(),
            rotate_min: c.rotate_min,
            pause_covered: c.pause_covered,
            pause_battery: c.pause_battery,
            autostart: self.autostart,
            check_updates: c.check_updates,
            new_version: self.new_version.as_ref().map(|v| v.0.clone()),
            has_repo: update::repository().is_some(),
            ..Model::default()
        }
    }

    fn render(&mut self) {
        let (Some(surface), Some(player)) = (self.surface.as_ref(), self.player.as_mut()) else { return };
        if player.render(surface, self.config.fit).is_err() {
            // Placa de video reiniciou (atualizacao de driver, suspensao): recria tudo.
            self.player = None;
            self.playing = false;
            self.pending = true;
        }
    }
}

/// Atualiza o painel, se estiver aberto.
pub fn refresh_panel() {
    if panel::current().is_none() {
        return;
    }
    if let Some(model) = with_app(|a| a.model()) {
        panel::update(model);
    }
}

/// Menus e caixas de dialogo tem laco proprio: um temporizador mantem o video rodando.
fn keep_playing<R>(window: HWND, modal: impl FnOnce() -> R) -> R {
    unsafe { SetTimer(Some(window), TIMER_MODAL, 15, None) };
    let result = modal();
    unsafe {
        let _ = KillTimer(Some(window), TIMER_MODAL);
    }
    result
}

/// Abre um video escolhido pela pessoa e o guarda na lista.
pub fn load(path: String) {
    let result = with_app(|a| {
        logic::push_recent(&mut a.config.recents, &path);
        a.config.video = path;
        a.user_paused = false;
        a.rotate.reset();
        system::save_config(&a.config);
        a.open_video()
    });
    refresh_panel();
    if let Some(Err(e)) = result {
        message_box(&e);
    }
}

pub fn set_volume(volume: u32) {
    with_app(|a| {
        a.config.volume = volume;
        a.config.muted = volume == 0;
        if let Some(p) = &a.player {
            p.set_muted(a.config.muted);
            p.set_volume(volume);
        }
    });
    refresh_panel();
}

pub fn save_settings() {
    with_app(|a| system::save_config(&a.config));
}

/// Aplica uma acao do painel ou do menu.
pub fn perform(window: HWND, action: Action) {
    // As caixas de dialogo ficam fora do emprestimo do estado: o video continua rodando.
    match action {
        Action::Choose => {
            let owner = panel::current().unwrap_or(window);
            let lang = current_lang();
            if let Some(path) = keep_playing(window, || system::pick_video(owner, lang)) {
                load(path);
            }
            return;
        }
        Action::PickFolder => {
            let owner = panel::current().unwrap_or(window);
            let lang = current_lang();
            if let Some(folder) = keep_playing(window, || system::pick_folder(owner, lang)) {
                choose_folder(folder);
            }
            return;
        }
        Action::Recent(i) => {
            if let Some(Some(path)) = with_app(|a| a.config.recents.get(i).cloned()) {
                load(path);
            }
            return;
        }
        Action::ToggleAutostart => {
            let on = with_app(|a| !a.autostart);
            if let Some(on) = on {
                system::set_autostart(on);
                let now = system::autostart_enabled();
                with_app(|a| {
                    a.autostart = now;
                    a.config.autostart_exe = if now { system::current_exe() } else { String::new() };
                    system::save_config(&a.config);
                });
                refresh_panel();
            }
            return;
        }
        Action::PickColor => {
            let owner = panel::current().unwrap_or(window);
            let initial = with_app(|a| a.config.theme.accent).unwrap_or(Theme::default().accent);
            if let Some(color) = keep_playing(window, || system::pick_color(owner, initial)) {
                with_app(|a| {
                    a.config.theme.accent = color;
                    system::save_config(&a.config);
                });
                refresh_panel();
            }
            return;
        }
        Action::NewsApps => {
            with_app(|a| {
                a.config.news_seen = VERSION.to_string();
                system::save_config(&a.config);
            });
            panel::show_tab(window, Tab::Apps);
            refresh_panel();
            return;
        }
        Action::OpenSite => system::open_url(crate::author::SITE),
        Action::OpenMotionBgs => system::open_url(MOTIONBGS_URL),
        Action::OpenPaypal => system::open_url(PAYPAL_URL),
        Action::OpenLiguePc => system::open_url(LIGUEPC_URL),
        Action::OpenJarvis => system::open_url(JARVIS_URL),
        Action::OpenCreator => system::open_url(CREATOR_GITHUB),
        // "Conhecer": abre o site e o cartao nao volta mais nesta versao.
        Action::NewsOpen => system::open_url(LIGUEPC_URL),
        Action::OpenUpdate => {
            if let Some(Some(url)) = with_app(|a| a.new_version.as_ref().map(|v| v.1.clone())) {
                system::open_url(&url);
            }
        }
        Action::OpenLog => system::open_log(),
        Action::Gmail => system::open_gmail(current_lang()),
        Action::MailApp => system::open_mail_app(current_lang()),
        Action::GitHubIssue => {
            if let Some(repo) = update::repository() {
                system::open_url(&format!("https://github.com/{repo}/issues/new"));
            }
        }
        _ => {}
    }

    let check_now = with_app(|a| {
        let mut check_now = false;
        match action {
            Action::TogglePause => a.user_paused = !a.user_paused,
            Action::ToggleSound => {
                a.config.muted = !a.config.muted;
                if !a.config.muted && a.config.volume == 0 {
                    a.config.volume = 50;
                }
                if let Some(p) = &a.player {
                    p.set_muted(a.config.muted);
                    p.set_volume(a.config.volume);
                }
            }
            Action::SetFit(fit) => a.config.fit = fit,
            Action::ForgetRecent(i) => {
                if i < a.config.recents.len() {
                    a.config.recents.remove(i);
                }
            }
            Action::ForgetFolder => {
                a.config.folder.clear();
                a.rotate.reset();
            }
            Action::Rotate(minutes) => {
                a.config.rotate_min = minutes;
                a.rotate.reset();
            }
            Action::SetLang(choice) => {
                a.config.lang = choice;
                a.lang = choice.unwrap_or_else(system::system_language);
                a.refresh_tip();
            }
            Action::SetTheme(mode) => a.config.theme.mode = mode,
            Action::SetAccent(color) => a.config.theme.accent = color,
            Action::ResetColors => a.config.theme = Theme::default(),
            Action::ToggleNews => a.config.news_off = !a.config.news_off,
            Action::NewsOpen | Action::NewsClose => a.config.news_seen = VERSION.to_string(),
            Action::NewsNever => {
                a.config.news_seen = VERSION.to_string();
                a.config.news_off = true;
            }
            Action::ToggleCovered => a.config.pause_covered = !a.config.pause_covered,
            Action::ToggleBattery => a.config.pause_battery = !a.config.pause_battery,
            Action::ToggleUpdates => {
                a.config.check_updates = !a.config.check_updates;
                check_now = a.config.check_updates;
                if !check_now {
                    a.new_version = None;
                }
            }
            Action::RemoveVideo => {
                a.config.video.clear();
                a.config.rotate_min = 0;
                a.close_video();
            }
            _ => {}
        }
        system::save_config(&a.config);
        if let Some(p) = &mut a.player {
            p.invalidate();
        }
        a.update_state();
        check_now
    });
    if check_now == Some(true) {
        update::check(window);
    }
    refresh_panel();
}

/// Todos os videos da pasta entram em "Meus videos" e passam a se revezar.
fn choose_folder(folder: String) {
    let files = system::list_media(&folder);
    if files.is_empty() {
        message_box(t(current_lang(), S::ErrFolderEmpty));
        return;
    }
    let first = with_app(|a| {
        logic::add_folder(&mut a.config.recents, &files);
        a.config.folder = folder;
        if a.config.rotate_min == 0 {
            a.config.rotate_min = 15;
        }
        a.rotate.reset();
        system::save_config(&a.config);
        // Mantem o video atual se ele ja for da pasta.
        (!files.iter().any(|f| f.eq_ignore_ascii_case(&a.config.video))).then(|| files[0].clone())
    });
    match first {
        Some(Some(path)) => load(path),
        _ => refresh_panel(),
    }
}

unsafe fn tray(window: HWND, action: NOTIFY_ICON_MESSAGE) {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        ..Default::default()
    };
    let instance = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
    data.hIcon = LoadIconW(instance, PCWSTR(1 as *const u16)).unwrap_or_default();
    TIP.with(|tip| {
        let tip = tip.borrow();
        let limit = data.szTip.len() - 1;
        for (slot, c) in data.szTip.iter_mut().take(limit).zip(tip.encode_utf16()) {
            *slot = c;
        }
    });
    let ok = Shell_NotifyIconW(action, &data).as_bool();
    if action != NIM_DELETE {
        TRAY_OK.store(ok, Ordering::Relaxed);
    }
}

/// Aviso do Windows perto do relogio; clicar nele abre o painel com o botao de baixar.
unsafe fn notify_update(window: HWND, version: &str, lang: Lang) {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };
    let title = t(lang, S::NotifyTitle).encode_utf16();
    let text = fmt(t(lang, S::NotifyText), &[version]);
    for (slot, c) in data.szInfoTitle.iter_mut().take(63).zip(title) {
        *slot = c;
    }
    for (slot, c) in data.szInfo.iter_mut().take(255).zip(text.encode_utf16()) {
        *slot = c;
    }
    let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
}

unsafe fn show_menu(window: HWND) {
    // Copia o estado antes: o menu abre um laco de mensagens proprio.
    let Some((paused, muted, has_video, has_folder, lang)) = with_app(|a| {
        let can_next = !a.config.folder.is_empty() || a.config.recents.len() > 1;
        (a.user_paused, a.config.muted, a.player.is_some(), can_next, a.lang)
    }) else {
        return;
    };
    let Ok(menu) = CreatePopupMenu() else { return };
    let item = |id: usize, key: S, checked: bool, enabled: bool| {
        let text = HSTRING::from(t(lang, key));
        let mut flags = MF_STRING;
        if checked {
            flags |= MF_CHECKED;
        }
        if !enabled {
            flags |= MF_GRAYED;
        }
        let _ = AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr()));
    };
    item(ID_PANEL, S::MenuOpen, false, true);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    item(ID_OPEN, S::MenuChoose, false, true);
    item(ID_PAUSE, if paused { S::MenuResume } else { S::MenuPause }, false, has_video);
    item(ID_NEXT, S::MenuNext, false, has_folder);
    item(ID_SOUND, S::MenuSound, !muted, true);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    item(ID_CONTACT, S::MenuContact, false, true);
    item(ID_LOG, S::MenuLog, false, true);
    item(ID_EXIT, S::MenuExit, false, true);
    let _ = SetMenuDefaultItem(menu, ID_PANEL as u32, 0);

    let mut point = POINT::default();
    let _ = GetCursorPos(&mut point);
    let _ = SetForegroundWindow(window);
    let chosen = keep_playing(window, || {
        TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, point.x, point.y, None, window, None)
    });
    let _ = DestroyMenu(menu);
    let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));

    match chosen.0 as usize {
        ID_PANEL => panel::show(window),
        ID_OPEN => perform(window, Action::Choose),
        ID_PAUSE => perform(window, Action::TogglePause),
        ID_SOUND => perform(window, Action::ToggleSound),
        ID_NEXT => {
            if let Some(Some(path)) = with_app(App::next_video) {
                load(path);
            }
        }
        ID_CONTACT => panel::show_tab(window, Tab::Contact),
        ID_LOG => system::open_log(),
        ID_EXIT => {
            let _ = DestroyWindow(window);
        }
        _ => {}
    }
}

fn on_timer(window: HWND) {
    // Logo apos o login a barra de tarefas pode nao existir: insiste ate o icone entrar.
    if !TRAY_OK.load(Ordering::Relaxed) {
        unsafe {
            tray(window, NIM_ADD);
            if !TRAY_OK.load(Ordering::Relaxed) {
                tray(window, NIM_MODIFY);
            }
        }
    }
    // Quem deixa o PC ligado tambem e avisado: confere de novo uma vez por dia.
    let daily = with_app(|a| {
        a.update_ticks += 1;
        let due = a.update_ticks >= TICKS_PER_DAY;
        if due {
            a.update_ticks = 0;
        }
        due && a.config.check_updates
    });
    if daily == Some(true) {
        update::check(window);
    }
    match with_app(App::watch) {
        Some(Ok(Some(next))) => load(next),
        Some(Err(e)) => message_box(&e),
        _ => refresh_panel(),
    }
}

unsafe extern "system" fn control_proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            match lparam.0 as u32 {
                WM_LBUTTONUP | NIN_BALLOON_CLICK => {
                    panel::show(window);
                    check_on_open(window);
                }
                WM_RBUTTONUP => show_menu(window),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_MODAL {
                with_app(App::render);
            } else {
                on_timer(window);
            }
            LRESULT(0)
        }
        WM_SHOW_PANEL => {
            panel::show(window);
            check_on_open(window);
            LRESULT(0)
        }
        WM_MODAL_LOOP => {
            if wparam.0 == 1 {
                SetTimer(Some(window), TIMER_MODAL, 15, None);
            } else {
                let _ = KillTimer(Some(window), TIMER_MODAL);
            }
            LRESULT(0)
        }
        WM_UPDATE_INFO => {
            // O conteudo veio da internet: so e aceito se passar pela validacao.
            let text = Box::from_raw(lparam.0 as *mut String);
            let Some(repo) = update::repository() else { return LRESULT(0) };
            let prefix = format!("https://github.com/{repo}/");
            if let Some(found) = logic::parse_update(&text, VERSION, &prefix) {
                let version = found.0.clone();
                // Avisa uma unica vez por versao.
                let first_time = with_app(|a| {
                    let new = a.config.check_updates && a.new_version.as_ref() != Some(&found);
                    if new {
                        a.new_version = Some(found);
                    }
                    new
                });
                if first_time == Some(true) {
                    notify_update(window, &version, current_lang());
                    refresh_panel();
                }
            }
            LRESULT(0)
        }
        WM_MEDIA_EVENT => {
            let generation = (wparam.0 >> 16) as u32;
            let event = (wparam.0 & 0xFFFF) as i32;
            // Eventos repetitivos (progresso, tempo) ficam fora do diagnostico.
            if event != MF_MEDIA_ENGINE_EVENT_TIMEUPDATE.0 && event != MF_MEDIA_ENGINE_EVENT_PROGRESS.0 {
                system::log(&format!("evento {event} (0x{:08X})", lparam.0 as u32));
            }
            if event == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 {
                let silent = with_app(|a| {
                    a.player.as_ref().is_some_and(|p| p.generation == generation && !p.has_video())
                });
                if silent == Some(true) {
                    system::log("sem faixa de video decodificavel");
                    with_app(App::close_video);
                    message_box(t(current_lang(), S::ErrNoDecode));
                }
            } else if event == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 {
                with_app(App::apply_state);
            } else if event == MF_MEDIA_ENGINE_EVENT_ERROR.0 {
                // So o erro do video atual gera aviso.
                let current = with_app(|a| {
                    let current = a.player.as_ref().is_some_and(|p| p.generation == generation);
                    if current {
                        a.close_video();
                    }
                    current
                });
                if current == Some(true) {
                    message_box(&fmt(t(current_lang(), S::ErrPlay), &[&format!("{:08X}", lparam.0 as u32)]));
                }
            }
            LRESULT(0)
        }
        WM_COPYDATA => {
            let data = &*(lparam.0 as *const COPYDATASTRUCT);
            if data.dwData == COPY_OPEN && !data.lpData.is_null() {
                let bytes = std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize);
                if let Ok(path) = String::from_utf8(bytes.to_vec()) {
                    load(path);
                }
            }
            LRESULT(1)
        }
        WM_DISPLAYCHANGE => {
            with_app(App::rebuild_surface);
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            with_app(|a| {
                match wparam.0 as u32 {
                    WTS_SESSION_LOCK => a.locked = true,
                    WTS_SESSION_UNLOCK => a.locked = false,
                    _ => {}
                }
                a.update_state();
            });
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            if wparam.0 as u32 == PBT_POWERSETTINGCHANGE {
                let setting = &*(lparam.0 as *const POWERBROADCAST_SETTING);
                let guid: GUID = setting.PowerSetting;
                if guid == GUID_CONSOLE_DISPLAY_STATE {
                    with_app(|a| {
                        a.display_off = setting.Data[0] == 0;
                        a.update_state();
                    });
                }
            }
            LRESULT(1)
        }
        WM_DESTROY => {
            if let Some(open) = panel::current() {
                let _ = DestroyWindow(open);
            }
            tray(window, NIM_DELETE);
            with_app(App::close_video);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => {
            // O Explorer reiniciou: recoloca o icone e o video.
            if with_app(|a| a.taskbar_created) == Some(msg) {
                tray(window, NIM_ADD);
                with_app(App::rebuild_surface);
                return LRESULT(0);
            }
            DefWindowProcW(window, msg, wparam, lparam)
        }
    }
}

/// Caminho recebido por linha de comando (arrastar um video sobre o .exe).
fn argument_video() -> Option<String> {
    let arg = std::env::args_os().nth(1)?;
    let path = std::path::absolute(arg).ok()?;
    path.is_file().then(|| path.to_string_lossy().into_owned())
}

fn has_flag(flag: &str) -> bool {
    std::env::args().any(|a| a == flag)
}

/// Ja existe uma copia aberta: entrega o video ou pede para ela mostrar o painel.
unsafe fn talk_to_running(path: Option<&str>) {
    let Ok(other) = FindWindowW(CONTROL_CLASS, None) else { return };
    let mut process = 0u32;
    GetWindowThreadProcessId(other, Some(&mut process));
    let _ = AllowSetForegroundWindow(process);
    match path {
        Some(path) => {
            let data = COPYDATASTRUCT {
                dwData: COPY_OPEN,
                cbData: path.len() as u32,
                lpData: path.as_ptr() as *mut _,
            };
            SendMessageW(other, WM_COPYDATA, Some(WPARAM(0)), Some(LPARAM(&data as *const _ as isize)));
        }
        None => {
            let _ = PostMessageW(Some(other), WM_SHOW_PANEL, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn run() {
    unsafe {
        // Usado pelo desinstalador.
        if has_flag("--cleanup") {
            system::set_autostart(false);
            return;
        }
        let argument = argument_video();
        let started_by_windows = has_flag("--auto");
        // Apenas uma copia aberta por vez.
        let _mutex = CreateMutexW(None, false, w!("Local\\VideoDeskSingleton"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !started_by_windows {
                talk_to_running(argument.as_deref());
            }
            return;
        }

        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return;
        }
        if MFStartup(MF_VERSION, MFSTARTUP_FULL).is_err() {
            message_box(t(system::system_language(), S::ErrNoMedia));
            return;
        }

        system::start_log();
        desktop::register_class();
        let instance = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
        let class = WNDCLASSW {
            lpfnWndProc: Some(control_proc),
            hInstance: instance.unwrap_or_default(),
            lpszClassName: CONTROL_CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        let Ok(window) = CreateWindowExW(
            WS_EX_TOOLWINDOW, CONTROL_CLASS, w!("VideoDesk"), WS_POPUP,
            0, 0, 0, 0, None, None, instance, None,
        ) else {
            return;
        };

        let mut config = system::load_config();
        let lang = config.lang.unwrap_or_else(system::system_language);
        if let Some(path) = argument {
            config.video = path;
        }
        // Grava (ou repoe) os videos que vem dentro do programa. O primeiro e o padrao.
        let bundled: Vec<String> = BUNDLED_VIDEOS
            .iter()
            .filter_map(|(name, bytes)| system::install_video(name, bytes))
            .collect();
        // Primeira execucao sem video escolhido: usa o video padrao.
        if config.fresh && config.video.is_empty() {
            if let Some(path) = bundled.first() {
                config.video = path.clone();
            }
        }
        // Quem vem de uma versao anterior ja entra com o video atual na lista.
        if !config.video.is_empty() {
            let video = config.video.clone();
            logic::push_recent(&mut config.recents, &video);
        }
        // Uma unica vez (instalacao nova ou atualizacao): as amostras entram em "Meus videos".
        if !config.samples_added && bundled.len() == BUNDLED_VIDEOS.len() {
            logic::add_missing(&mut config.recents, &bundled);
            config.samples_added = true;
        }
        // Primeira execucao: "Iniciar com o Windows" ja vem ligado (a pessoa pode desligar no painel)
        // e o cartao de novidades fica para as proximas atualizacoes.
        if config.fresh {
            system::set_autostart(true);
            config.autostart_exe = system::current_exe();
            config.news_seen = VERSION.to_string();
            system::log("primeira execucao: inicio com o Windows ligado por padrao");
        }
        // Se o programa mudou de pasta (instalacao), o inicio automatico passa a apontar para ca.
        let autostart = system::autostart_enabled();
        if autostart && config.autostart_exe != system::current_exe() {
            system::set_autostart(true);
            config.autostart_exe = system::current_exe();
        }
        system::save_config(&config);
        let check_updates = config.check_updates;

        APP.with(|a| {
            *a.borrow_mut() = Some(App {
                window,
                config,
                lang,
                player: None,
                surface: None,
                generation: 0,
                user_paused: false,
                locked: false,
                display_off: false,
                playing: false,
                reason: None,
                pending: false,
                taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
                autostart,
                rotate: logic::RotateClock::default(),
                new_version: None,
                update_ticks: 0,
            })
        });

        with_app(|a| a.refresh_tip());
        tray(window, NIM_ADD);
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        let _ = RegisterPowerSettingNotification(
            HANDLE(window.0), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        SetTimer(Some(window), TIMER_WATCH, 500, None);

        if let Some(Err(e)) = with_app(App::open_video) {
            message_box(&e);
        }
        // Aberto pela pessoa: mostra a janela principal. No login: so o icone.
        if !started_by_windows {
            panel::show(window);
        }
        if check_updates {
            update::check(window);
        }

        message_loop();

        with_app(App::close_video);
        APP.with(|a| *a.borrow_mut() = None);
        let _ = MFShutdown();
        CoUninitialize();
    }
}

/// Dorme ate chegar uma mensagem; enquanto o video toca, acorda a cada 8 ms para buscar quadros.
unsafe fn message_loop() {
    let timer = CreateWaitableTimerExW(
        None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0,
    )
    // Windows 10 antigo nao tem o temporizador de alta resolucao.
    .or_else(|_| CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0))
    .ok();
    let mut armed = false;
    let mut msg = MSG::default();
    loop {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_QUIT {
                if let Some(t) = timer {
                    let _ = CloseHandle(t);
                }
                return;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let playing = with_app(|a| a.playing) == Some(true);
        match timer {
            Some(t) if playing => {
                if !armed {
                    let due = -80_000i64; // 8 ms em unidades de 100 ns
                    armed = SetWaitableTimer(t, &due, 0, None, None, false).is_ok();
                }
                let woke = MsgWaitForMultipleObjects(Some(&[t]), false, 100, QS_ALLINPUT);
                if woke == WAIT_OBJECT_0 {
                    armed = false;
                    with_app(App::render);
                }
            }
            _ => {
                // Pausado: um quadro pendente (troca de ajuste ou de monitor) ainda e desenhado.
                with_app(App::render);
                MsgWaitForMultipleObjects(None, false, 500, QS_ALLINPUT);
            }
        }
    }
}
