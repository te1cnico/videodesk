//! Regras puras (sem API do Windows), testaveis em qualquer sistema.

use crate::i18n::{t, Lang, S};
use crate::theme::{parse_hex, Mode, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// Preenche a tela inteira, cortando as sobras.
    Cover,
    /// Mostra o video inteiro, com barras pretas.
    Contain,
    /// Estica para o tamanho da tela.
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Recorte do video em coordenadas normalizadas (0.0 a 1.0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

const FULL: Crop = Crop { left: 0.0, top: 0.0, right: 1.0, bottom: 1.0 };

/// Calcula qual parte do video usar e onde desenhar dentro de um monitor.
pub fn place(fit: Fit, video_w: u32, video_h: u32, monitor: Rect) -> (Crop, Rect) {
    let mw = (monitor.right - monitor.left) as f64;
    let mh = (monitor.bottom - monitor.top) as f64;
    if video_w == 0 || video_h == 0 || mw <= 0.0 || mh <= 0.0 {
        return (FULL, monitor);
    }
    let video = video_w as f64 / video_h as f64;
    let screen = mw / mh;
    match fit {
        Fit::Stretch => (FULL, monitor),
        Fit::Cover => {
            let mut crop = FULL;
            if video > screen {
                let keep = (screen / video) as f32;
                crop.left = (1.0 - keep) / 2.0;
                crop.right = 1.0 - crop.left;
            } else {
                let keep = (video / screen) as f32;
                crop.top = (1.0 - keep) / 2.0;
                crop.bottom = 1.0 - crop.top;
            }
            (crop, monitor)
        }
        Fit::Contain => {
            let (w, h) = if video > screen { (mw, mw / video) } else { (mh * video, mh) };
            let left = monitor.left + ((mw - w) / 2.0).round() as i32;
            let top = monitor.top + ((mh - h) / 2.0).round() as i32;
            let dst = Rect { left, top, right: left + w.round() as i32, bottom: top + h.round() as i32 };
            (FULL, dst)
        }
    }
}

/// Pedaco da tela do GIF ocupado por um quadro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Desenha um quadro BGRA sobre a tela BGRA. Pixels transparentes mantem o que havia antes.
pub fn blit(canvas: &mut [u8], width: u32, height: u32, frame: &[u8], area: Area) {
    for row in 0..area.h.min(height.saturating_sub(area.y)) {
        for col in 0..area.w.min(width.saturating_sub(area.x)) {
            let from = ((row * area.w + col) * 4) as usize;
            let to = (((area.y + row) * width + area.x + col) * 4) as usize;
            if frame[from + 3] != 0 {
                canvas[to..to + 4].copy_from_slice(&frame[from..from + 4]);
            }
        }
    }
}

/// Pinta a area de preto (descarte "restaurar fundo" do GIF).
pub fn clear(canvas: &mut [u8], width: u32, height: u32, area: Area) {
    for row in area.y..area.y.saturating_add(area.h).min(height) {
        for col in area.x..area.x.saturating_add(area.w).min(width) {
            let to = ((row * width + col) * 4) as usize;
            canvas[to..to + 4].copy_from_slice(&[0, 0, 0, 255]);
        }
    }
}

/// Tempo do quadro em milissegundos. Como os navegadores, trata 0 ou 1 centesimo como 100 ms.
pub fn gif_delay_ms(centiseconds: u16) -> u64 {
    if centiseconds < 2 { 100 } else { centiseconds as u64 * 10 }
}

/// Definicao da tarefa agendada que abre o programa assim que o usuario entra.
pub fn task_xml(user: &str, exe: &str) -> String {
    let escape = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command><Arguments>--auto</Arguments></Exec></Actions>
</Task>"#,
        user = escape(user),
        exe = escape(exe),
    )
}

pub const MAX_RECENTS: usize = 100;
pub const ROTATE_CHOICES: [u32; 5] = [0, 5, 15, 30, 60];
const MEDIA: [&str; 8] = ["mp4", "gif", "m4v", "mov", "wmv", "avi", "mkv", "webm"];

/// Relogio da troca automatica. Conta o tempo real: uma pausa do sistema (janela maximizada,
/// bateria, tela bloqueada) so adia a troca, sem congelar o relogio.
#[derive(Default)]
pub struct RotateClock {
    elapsed_ms: u64,
    last_ms: Option<u64>,
}

impl RotateClock {
    pub fn reset(&mut self) {
        *self = RotateClock::default();
    }

    /// Devolve `true` quando e hora de trocar. `held`: pausa pedida pela pessoa (o tempo nao anda).
    /// `visible`: o video pode ser trocado agora.
    pub fn tick(&mut self, now_ms: u64, minutes: u32, held: bool, visible: bool) -> bool {
        let last = self.last_ms.replace(now_ms).unwrap_or(now_ms);
        if minutes == 0 {
            self.elapsed_ms = 0;
            return false;
        }
        if held {
            return false;
        }
        self.elapsed_ms += now_ms.saturating_sub(last);
        visible && self.elapsed_ms >= u64::from(minutes) * 60_000
    }
}

/// Acrescenta ao fim da lista o que ainda nao esta nela (videos que vem com o programa).
pub fn add_missing(list: &mut Vec<String>, paths: &[String]) {
    for path in paths {
        if list.len() < MAX_RECENTS && !list.iter().any(|p| p.eq_ignore_ascii_case(path)) {
            list.push(path.clone());
        }
    }
}

/// Por que o video esta parado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pause {
    Manual,
    Locked,
    DisplayOff,
    Battery,
    Covered,
}

impl Pause {
    pub fn label(self, lang: Lang) -> &'static str {
        t(
            lang,
            match self {
                Pause::Manual => S::PauseManual,
                Pause::Locked => S::PauseLocked,
                Pause::DisplayOff => S::PauseDisplayOff,
                Pause::Battery => S::PauseBattery,
                Pause::Covered => S::PauseCovered,
            },
        )
    }
}

/// Escolhe o motivo mais relevante; `None` significa que o video deve tocar.
pub fn pause_reason(manual: bool, locked: bool, display_off: bool, battery: bool, covered: bool) -> Option<Pause> {
    [
        (manual, Pause::Manual),
        (locked, Pause::Locked),
        (display_off, Pause::DisplayOff),
        (battery, Pause::Battery),
        (covered, Pause::Covered),
    ]
    .into_iter()
    .find_map(|(on, why)| on.then_some(why))
}

/// Video novo entra no topo; o que ja esta na lista fica onde esta.
pub fn push_recent(list: &mut Vec<String>, path: &str) {
    if !list.iter().any(|p| p.eq_ignore_ascii_case(path)) {
        list.insert(0, path.to_string());
        list.truncate(MAX_RECENTS);
    }
}

/// Poe todos os videos de uma pasta no topo da lista, na ordem deles e sem repetir.
pub fn add_folder(list: &mut Vec<String>, files: &[String]) {
    list.retain(|p| !files.iter().any(|f| f.eq_ignore_ascii_case(p)));
    list.splice(0..0, files.iter().cloned());
    list.truncate(MAX_RECENTS);
}

pub fn is_media(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| MEDIA.iter().any(|m| e.eq_ignore_ascii_case(m)))
}

/// Proximo arquivo da pasta depois do atual (a lista deve estar ordenada).
pub fn next_after<'a>(files: &'a [String], current: &str) -> Option<&'a String> {
    let position = files.iter().position(|f| f.eq_ignore_ascii_case(current));
    match position {
        Some(i) => files.get((i + 1) % files.len()),
        None => files.first(),
    }
}

/// Nome do arquivo, aceitando barras do Windows em qualquer sistema.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// "dono/projeto" do GitHub, so com caracteres seguros para montar enderecos.
pub fn valid_repo(repo: &str) -> bool {
    let ok = |part: &str| {
        !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    repo.split_once('/').is_some_and(|(owner, name)| ok(owner) && ok(name))
}

/// Codifica um texto para usar dentro de um link (mailto, Gmail).
pub fn encode_url(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.trim().split('.').map(|p| p.parse::<u32>().ok());
    let result = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(result)
}

/// Le o `versao.txt` publicado junto da versao. So avisa se for mais nova e o link for do proprio projeto.
pub fn parse_update(text: &str, current: &str, prefix: &str) -> Option<(String, String)> {
    let value = |key: &str| {
        text.trim_start_matches('\u{feff}')
            .lines()
            .find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix('='))
            .map(str::trim)
    };
    let new = value("versao")?;
    let url = value("url")?;
    let safe = url.starts_with(prefix) && url.chars().all(|c| c.is_ascii_graphic() && c != '"');
    (safe && version(new)? > version(current)?).then(|| (new.to_string(), url.to_string()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub video: String,
    pub muted: bool,
    pub fit: Fit,
    pub pause_covered: bool,
    pub pause_battery: bool,
    pub volume: u32,
    pub recents: Vec<String>,
    pub folder: String,
    pub rotate_min: u32,
    pub check_updates: bool,
    /// Caminho do programa registrado para iniciar com o Windows.
    pub autostart_exe: String,
    /// `None` = automatico (idioma do Windows).
    pub lang: Option<Lang>,
    pub theme: Theme,
    /// Nao mostrar o cartao de novidades do criador.
    pub news_off: bool,
    /// Ultima versao cujo cartao de novidades ja foi visto.
    pub news_seen: String,
    /// Os videos de amostra ja entraram na lista (assim um item removido nao volta).
    pub samples_added: bool,
    /// Primeira execucao (nao havia arquivo de configuracao). Nao e gravado.
    pub fresh: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            video: String::new(),
            muted: true,
            fit: Fit::Cover,
            pause_covered: false,
            pause_battery: true,
            volume: 60,
            recents: Vec::new(),
            folder: String::new(),
            rotate_min: 0,
            check_updates: true,
            autostart_exe: String::new(),
            lang: None,
            theme: Theme::default(),
            news_off: false,
            news_seen: String::new(),
            samples_added: false,
            fresh: false,
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let on = value.trim() == "1";
            match key.trim() {
                "video" => c.video = value.trim().to_string(),
                "mudo" => c.muted = on,
                "ajuste" => {
                    c.fit = match value.trim() {
                        "ajustar" => Fit::Contain,
                        "esticar" => Fit::Stretch,
                        _ => Fit::Cover,
                    }
                }
                // Nome novo na 1.6.2: a opcao passa a vir desligada tambem para quem atualiza.
                "pausar_maximizada" => c.pause_covered = on,
                "amostras" => c.samples_added = on,
                "pausar_bateria" => c.pause_battery = on,
                "volume" => c.volume = value.trim().parse().unwrap_or(c.volume).min(100),
                "recente" if c.recents.len() < MAX_RECENTS => c.recents.push(value.trim().to_string()),
                "pasta" => c.folder = value.trim().to_string(),
                "troca_min" => c.rotate_min = value.trim().parse().unwrap_or(0).min(1440),
                "avisar_versao" => c.check_updates = on,
                "inicio_exe" => c.autostart_exe = value.trim().to_string(),
                "idioma" => c.lang = Lang::from_code(value),
                "tema" => c.theme.mode = Mode::from_key(value),
                "cor" => c.theme.accent = parse_hex(value).unwrap_or(c.theme.accent),
                "novidades_off" => c.news_off = on,
                "novidades_visto" => c.news_seen = value.trim().to_string(),
                _ => {}
            }
        }
        c
    }

    pub fn serialize(&self) -> String {
        let fit = match self.fit {
            Fit::Cover => "preencher",
            Fit::Contain => "ajustar",
            Fit::Stretch => "esticar",
        };
        let mut text = format!(
            "video={}\nmudo={}\najuste={}\npausar_maximizada={}\npausar_bateria={}\n",
            self.video, self.muted as u8, fit, self.pause_covered as u8, self.pause_battery as u8
        );
        text += &format!(
            "volume={}\npasta={}\ntroca_min={}\navisar_versao={}\ninicio_exe={}\n",
            self.volume, self.folder, self.rotate_min, self.check_updates as u8, self.autostart_exe
        );
        text += &format!(
            "idioma={}\ntema={}\ncor={:06X}\nnovidades_off={}\nnovidades_visto={}\n",
            self.lang.map_or("auto", Lang::code),
            self.theme.mode.key(),
            self.theme.accent,
            self.news_off as u8,
            self.news_seen
        );
        text += &format!("amostras={}\n", self.samples_added as u8);
        for recent in &self.recents {
            text += &format!("recente={recent}\n");
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HD: Rect = Rect { left: 0, top: 0, right: 1920, bottom: 1080 };

    #[test]
    fn same_ratio_uses_everything() {
        for fit in [Fit::Cover, Fit::Contain, Fit::Stretch] {
            let (crop, dst) = place(fit, 1280, 720, HD);
            assert_eq!(dst, HD);
            assert!((crop.right - crop.left - 1.0).abs() < 1e-5);
            assert!((crop.bottom - crop.top - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn cover_crops_the_sides_of_a_wide_video() {
        let (crop, dst) = place(Fit::Cover, 2560, 1080, HD);
        assert_eq!(dst, HD);
        assert!((crop.left - 0.125).abs() < 1e-5 && (crop.right - 0.875).abs() < 1e-5);
        assert_eq!((crop.top, crop.bottom), (0.0, 1.0));
    }

    #[test]
    fn contain_adds_side_bars_on_second_monitor() {
        let monitor = Rect { left: 1920, top: 0, right: 3840, bottom: 1080 };
        let (_, dst) = place(Fit::Contain, 1080, 1080, monitor);
        assert_eq!(dst, Rect { left: 2340, top: 0, right: 3420, bottom: 1080 });
    }

    #[test]
    fn unknown_video_size_is_safe() {
        assert_eq!(place(Fit::Cover, 0, 0, HD), (FULL, HD));
    }

    #[test]
    fn config_round_trip_keeps_path_with_symbols() {
        let c = Config {
            video: r"C:\Vídeos\a=b #1 100%.mp4".into(),
            muted: false,
            fit: Fit::Contain,
            pause_covered: false,
            pause_battery: true,
            volume: 35,
            recents: vec![r"C:\a.mp4".into(), r"D:\b c.gif".into()],
            folder: r"C:\Vídeos".into(),
            rotate_min: 15,
            check_updates: false,
            autostart_exe: r"C:\VideoDesk.exe".into(),
            lang: Some(Lang::De),
            theme: Theme { mode: Mode::Light, accent: 0xFF8A3D },
            news_off: true,
            news_seen: "1.6.0".into(),
            samples_added: true,
            fresh: false,
        };
        assert_eq!(Config::parse(&c.serialize()), c);
    }

    #[test]
    fn gif_frame_keeps_background_where_transparent_and_clips() {
        let mut canvas = [1u8, 1, 1, 255].repeat(4); // tela 2x2
        let frame = [9, 9, 9, 255, 7, 7, 7, 0, 5, 5, 5, 255, 4, 4, 4, 255];
        blit(&mut canvas, 2, 2, &frame, Area { x: 0, y: 1, w: 2, h: 2 });
        assert_eq!(canvas, [1, 1, 1, 255, 1, 1, 1, 255, 9, 9, 9, 255, 1, 1, 1, 255]);
    }

    #[test]
    fn gif_clear_only_touches_its_area() {
        let mut canvas = [3u8, 3, 3, 255].repeat(4);
        clear(&mut canvas, 2, 2, Area { x: 1, y: 0, w: 5, h: 1 });
        assert_eq!(canvas, [3, 3, 3, 255, 0, 0, 0, 255, 3, 3, 3, 255, 3, 3, 3, 255]);
    }

    #[test]
    fn gif_very_short_delays_are_slowed_down() {
        assert_eq!((gif_delay_ms(0), gif_delay_ms(1), gif_delay_ms(4)), (100, 100, 40));
    }

    #[test]
    fn startup_task_escapes_the_path_and_never_expires() {
        let xml = task_xml("PC\\Ana", r"C:\A & B\VideoDesk.exe");
        assert!(xml.contains(r"<Command>C:\A &amp; B\VideoDesk.exe</Command>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
    }

    #[test]
    fn recents_move_to_top_without_duplicates() {
        let mut list = Vec::new();
        for i in 0..MAX_RECENTS + 2 {
            push_recent(&mut list, &format!("v{i}"));
        }
        assert_eq!(list.len(), MAX_RECENTS);
        // Escolher um que ja esta na lista nao muda a ordem (a troca automatica segue por ela).
        let before = list.clone();
        push_recent(&mut list, "V5");
        assert_eq!(list, before);
    }

    #[test]
    fn rotation_wraps_and_recovers() {
        let files: Vec<String> = ["1.mp4", "2.gif"].map(String::from).to_vec();
        assert_eq!(next_after(&files, "1.MP4").unwrap(), "2.gif");
        assert_eq!(next_after(&files, "2.gif").unwrap(), "1.mp4");
        assert_eq!(next_after(&files, "outro").unwrap(), "1.mp4");
        assert_eq!(next_after(&[], "x"), None);
        assert!(is_media("a.WebM") && !is_media("a.txt") && !is_media("mp4"));
    }

    #[test]
    fn rotation_clock_keeps_counting_while_a_window_covers_the_desktop() {
        let mut clock = RotateClock::default();
        assert!(!clock.tick(1_000, 5, false, true));
        // Janela maximizada por 5 minutos: nao troca escondido...
        assert!(!clock.tick(301_000, 5, false, false));
        // ...mas troca assim que o video volta a aparecer.
        assert!(clock.tick(301_500, 5, false, true));
    }

    #[test]
    fn rotation_clock_stops_on_manual_pause_and_when_turned_off() {
        let mut clock = RotateClock::default();
        clock.tick(0, 5, false, true);
        assert!(!clock.tick(600_000, 5, true, false));
        assert!(!clock.tick(600_500, 5, false, true));
        assert!(!clock.tick(900_000, 0, false, true));
        assert!(!clock.tick(900_500, 5, false, true));
        clock.reset();
        assert!(!clock.tick(2_000_000, 5, false, true));
    }

    #[test]
    fn maximized_window_pause_is_off_by_default_even_after_updating() {
        assert!(!Config::default().pause_covered);
        // A 1.6.1 gravava a opcao ligada em "pausar_coberto".
        assert!(!Config::parse("pausar_coberto=1\n").pause_covered);
        assert!(Config::parse("pausar_maximizada=1\n").pause_covered);
    }

    #[test]
    fn samples_join_the_list_without_removing_or_repeating() {
        let mut list: Vec<String> = ["meu.mp4", "A.mp4"].map(String::from).to_vec();
        add_missing(&mut list, &["a.mp4".to_string(), "b.mp4".to_string()]);
        assert_eq!(list, ["meu.mp4", "A.mp4", "b.mp4"]);
        assert!(MAX_RECENTS >= 20);
    }

    #[test]
    fn a_chosen_folder_puts_all_its_videos_on_top_of_the_list() {
        let mut list: Vec<String> = ["padrao.mp4", "B.mp4"].map(String::from).to_vec();
        add_folder(&mut list, &["a.mp4", "b.mp4", "c.mp4"].map(String::from));
        assert_eq!(list, ["a.mp4", "b.mp4", "c.mp4", "padrao.mp4"]);
    }

    #[test]
    fn manual_pause_wins_over_automatic_ones() {
        assert_eq!(pause_reason(true, false, false, true, true), Some(Pause::Manual));
        assert_eq!(pause_reason(false, false, false, false, true), Some(Pause::Covered));
        assert_eq!(pause_reason(false, false, false, false, false), None);
    }

    #[test]
    fn pause_reasons_are_translated() {
        assert_eq!(Pause::Battery.label(Lang::Pt), "na bateria");
        assert_eq!(Pause::Battery.label(Lang::En), "on battery");
    }

    #[test]
    fn old_config_without_new_keys_keeps_defaults() {
        let c = Config::parse("video=C:\\a.mp4\nmudo=0\n");
        assert_eq!((c.lang, c.theme, c.news_off), (None, Theme::default(), false));
        assert!(!c.fresh);
    }

    #[test]
    fn bad_theme_values_fall_back() {
        let c = Config::parse("idioma=klingon\ntema=rosa\ncor=xyz\n");
        assert_eq!((c.lang, c.theme), (None, Theme::default()));
    }

    /// Cada atualizacao precisa mexer nos quatro lugares; este teste nao deixa esquecer nenhum.
    #[test]
    fn version_is_the_same_everywhere_and_in_the_changelog() {
        let v = env!("CARGO_PKG_VERSION");
        let lock = include_str!("../Cargo.lock");
        let after = lock.split("name = \"videodesk\"").nth(1).expect("videodesk no Cargo.lock");
        assert!(after.lines().nth(1).unwrap().contains(&format!("\"{v}\"")), "Cargo.lock fora de sincronia");
        let nsi = include_str!("../installer/videodesk.nsi");
        assert!(nsi.contains(&format!("!define VERSION \"{v}\"")), "videodesk.nsi fora de sincronia");
        let log = include_str!("../CHANGELOG.md");
        assert!(log.contains(&format!("## [{v}]")), "CHANGELOG.md sem a versao {v}");
    }

    #[test]
    fn update_only_when_newer_and_from_own_project() {
        let prefix = "https://github.com/dono/videodesk/";
        let file = |v: &str, u: &str| format!("versao={v}\r\nurl={u}\r\n");
        let page = "https://github.com/dono/videodesk/releases/latest";
        assert!(parse_update(&file("1.10.0", page), "1.5.0", prefix).is_some());
        assert!(parse_update(&file("1.5.0", page), "1.5.0", prefix).is_none());
        assert!(parse_update(&file("9.0.0", "https://github.com/outro/x"), "1.5.0", prefix).is_none());
        assert!(parse_update("<!doctype html><html></html>", "1.5.0", prefix).is_none());
    }

    #[test]
    fn repository_names_and_links_are_safe() {
        assert!(valid_repo("Ezequiel-S/videodesk"));
        assert!(!valid_repo("semBarra") && !valid_repo("a/b/c") && !valid_repo("a/b?x"));
        assert_eq!(encode_url("Olá & fim\n"), "Ol%C3%A1%20%26%20fim%0A");
    }

    #[test]
    fn broken_config_falls_back_to_defaults() {
        assert_eq!(Config::parse("lixo\n\n???"), Config::default());
    }
}
