//! Painel em estilo HUD. Aqui so se decide O QUE desenhar e onde se pode clicar;
//! quem pinta e `panel.rs` (Windows). Assim o desenho pode ser conferido em testes.

use crate::author::{
    AUTHOR, EMAIL, JARVIS_URL, PAYPAL_QR, PAYPAL_SHORT, PIX_KEY, PIX_QR, LIGUEPC_URL,
};
use crate::i18n::{fmt, t, wrap, Lang, S};
use crate::logic::{Fit, Rect, ROTATE_CHOICES};
use crate::theme::{Mode, Theme, PRESETS};

pub const WIDTH: i32 = 780;
pub const HEIGHT: i32 = 560;
/// Linhas visiveis em "Meus videos".
pub const VISIBLE_RECENTS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    Back,
    Panel,
    Line,
    Accent,
    AccentDark,
    Text,
    Dim,
    Warn,
    White,
    Black,
    /// Cor exata (amostras de cor na aba Ajustes).
    Rgb(u32),
}

impl Color {
    /// 0xRRGGBB, de acordo com o tema.
    pub fn rgb(self, th: Theme) -> u32 {
        match self {
            Color::Back => th.back(),
            Color::Panel => th.panel(),
            Color::Line => th.line(),
            Color::Accent => th.accent(),
            Color::AccentDark => th.accent_dark(),
            Color::Text => th.text(),
            Color::Dim => th.dim(),
            Color::Warn => th.warn(),
            Color::White => 0xFFFFFF,
            Color::Black => 0x000000,
            Color::Rgb(c) => c,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    Fill(Rect, Color),
    Line(i32, i32, i32, i32, Color),
    Text { r: Rect, text: String, size: i32, color: Color, align: Align },
    /// Miniatura do video atual.
    Preview(Rect),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Control,
    Settings,
    Apps,
    Support,
    Contact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ShowTab(Tab),
    Choose,
    TogglePause,
    RemoveVideo,
    ToggleSound,
    Volume,
    SetFit(Fit),
    Recent(usize),
    ForgetRecent(usize),
    PickFolder,
    /// Deixa de usar a pasta: a troca volta a usar "Meus videos".
    ForgetFolder,
    /// Rola a lista "Meus videos" (`true` = para cima).
    ScrollRecents(bool),
    OpenMotionBgs,
    Rotate(u32),
    ToggleCovered,
    ToggleBattery,
    ToggleAutostart,
    ToggleUpdates,
    OpenUpdate,
    OpenSite,
    OpenLog,
    CopyKey,
    CopyCode,
    CopyEmail,
    Gmail,
    MailApp,
    GitHubIssue,
    // Doacao e apps do criador
    CopyPaypal,
    OpenPaypal,
    OpenLiguePc,
    OpenJarvis,
    OpenCreator,
    // Ajustes
    SetLang(Option<Lang>),
    SetTheme(Mode),
    SetAccent(u32),
    PickColor,
    ResetColors,
    ToggleNews,
    // Cartao de novidades
    NewsOpen,
    NewsApps,
    NewsClose,
    NewsNever,
}

/// Tudo o que o painel precisa saber para se desenhar.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Model {
    pub tab: Tab,
    pub lang: Lang,
    /// Escolha da pessoa; `None` = automatico.
    pub lang_choice: Option<Lang>,
    pub theme: Theme,
    pub version: String,
    /// Caminho completo (usado para a miniatura).
    pub video: String,
    pub video_name: String,
    /// Motivo da pausa, se houver (ja traduzido).
    pub paused: Option<String>,
    pub manual_pause: bool,
    pub muted: bool,
    pub volume: u32,
    pub fit: Option<Fit>,
    pub recents: Vec<String>,
    pub current_recent: Option<usize>,
    /// Primeiro item visivel de "Meus videos".
    pub scroll: usize,
    pub folder_name: String,
    pub rotate_min: u32,
    pub pause_covered: bool,
    pub pause_battery: bool,
    pub autostart: bool,
    pub check_updates: bool,
    pub new_version: Option<String>,
    /// Verdadeiro quando o programa foi compilado no GitHub.
    pub has_repo: bool,
    pub copied: Option<Action>,
    /// O cartao de novidades esta aberto (so depois de uma atualizacao).
    pub news: bool,
    /// Interruptor "mostrar novidades" dos Ajustes.
    pub news_enabled: bool,
}

#[derive(Default)]
pub struct Scene {
    pub theme: Theme,
    pub draws: Vec<Draw>,
    pub hits: Vec<(Rect, Action)>,
    /// Cor de fundo atras do que esta sendo desenhado (os cantos chanfrados a usam).
    bg: Color,
    lang: Lang,
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { left: x, top: y, right: x + w, bottom: y + h }
}

impl Scene {
    fn t(&self, key: S) -> &'static str {
        t(self.lang, key)
    }

    fn fill(&mut self, r: Rect, color: Color) {
        self.draws.push(Draw::Fill(r, color));
    }

    fn line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: Color) {
        self.draws.push(Draw::Line(x1, y1, x2, y2, color));
    }

    fn text(&mut self, r: Rect, text: impl Into<String>, size: i32, color: Color, align: Align) {
        self.draws.push(Draw::Text { r, text: text.into(), size, color, align });
    }

    /// Moldura com cantos chanfrados, a marca do estilo HUD.
    fn chamfer(&mut self, r: Rect, cut: i32, color: Color) {
        let (l, t, rr, b) = (r.left, r.top, r.right - 1, r.bottom - 1);
        let bg = self.bg;
        // Apaga os dois cantos cortados.
        for i in 0..cut {
            self.line(l, t + i, l + cut - i, t, bg);
            self.line(rr - i, b, rr + 1, b - i - 1, bg);
        }
        self.line(l + cut, t, rr, t, color);
        self.line(rr, t, rr, b - cut, color);
        self.line(rr, b - cut, rr - cut, b, color);
        self.line(rr - cut, b, l, b, color);
        self.line(l, b, l, t + cut, color);
        self.line(l, t + cut, l + cut, t, color);
    }

    /// Quatro cantoneiras em volta de uma area.
    fn brackets(&mut self, r: Rect, size: i32, color: Color) {
        for (x, dx) in [(r.left, size), (r.right - 1, -size)] {
            for (y, dy) in [(r.top, size), (r.bottom - 1, -size)] {
                self.line(x, y, x + dx, y, color);
                self.line(x, y, x, y + dy, color);
            }
        }
    }

    /// Raio feito de linhas (as fontes nao tem um emoji confiavel).
    fn bolt(&mut self, x: i32, y: i32, color: Color) {
        let points = [(x + 7, y), (x, y + 8), (x + 5, y + 8), (x + 2, y + 16), (x + 10, y + 6), (x + 5, y + 6), (x + 7, y)];
        for pair in points.windows(2) {
            self.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, color);
        }
    }

    fn section(&mut self, x: i32, y: i32, w: i32, title: &str) {
        self.fill(rect(x, y + 4, 3, 12), Color::Accent);
        self.text(rect(x + 10, y, w - 10, 20), title, 13, Color::Accent, Align::Left);
        self.line(x, y + 22, x + w, y + 22, Color::Line);
    }

    fn button_sized(&mut self, r: Rect, label: &str, size: i32, active: bool, action: Action) {
        self.fill(r, if active { Color::AccentDark } else { Color::Panel });
        self.chamfer(r, 8, if active { Color::Accent } else { Color::Line });
        self.text(r, label, size, if active { Color::Accent } else { Color::Text }, Align::Center);
        self.hits.push((r, action));
    }

    fn button(&mut self, r: Rect, label: &str, active: bool, action: Action) {
        self.button_sized(r, label, 14, active, action);
    }

    /// Chave liga/desliga com o rotulo ao lado.
    fn toggle(&mut self, x: i32, y: i32, w: i32, label: &str, on: bool, action: Action) {
        let track = rect(x, y + 5, 34, 16);
        self.fill(track, if on { Color::AccentDark } else { Color::Panel });
        self.chamfer(track, 4, if on { Color::Accent } else { Color::Line });
        let knob = if on { x + 20 } else { x + 3 };
        self.fill(rect(knob, y + 8, 11, 10), if on { Color::Accent } else { Color::Dim });
        self.text(rect(x + 44, y, w - 44, 26), label, 14, Color::Text, Align::Left);
        self.hits.push((rect(x, y, w, 26), action));
    }
}

/// Largura de uma aba, de acordo com o tamanho do texto.
fn tab_width(label: &str) -> i32 {
    (label.chars().count() as i32 * 8 + 18).max(52)
}

pub fn build(m: &Model) -> Scene {
    let mut s = Scene { theme: m.theme, lang: m.lang, bg: Color::Back, ..Scene::default() };
    s.fill(rect(0, 0, WIDTH, HEIGHT), Color::Back);

    // Cabecalho
    s.text(rect(20, 10, 160, 34), "VIDEODESK", 26, Color::Accent, Align::Left);
    s.text(rect(178, 22, 52, 18), format!("v{}", m.version), 12, Color::Dim, Align::Left);
    let mut x = 234;
    for (key, tab) in [
        (S::TabPanel, Tab::Control),
        (S::TabSettings, Tab::Settings),
        (S::TabApps, Tab::Apps),
        (S::TabSupport, Tab::Support),
        (S::TabContact, Tab::Contact),
    ] {
        let label = s.t(key);
        let w = tab_width(label);
        s.button_sized(rect(x, 16, w, 28), label, 13, m.tab == tab, Action::ShowTab(tab));
        x += w + 3;
    }
    let (status, color) = match (&m.paused, m.video.is_empty()) {
        (_, true) => (s.t(S::StNoVideo), Color::Dim),
        (Some(_), _) => (s.t(S::StPaused), Color::Warn),
        (None, _) => (s.t(S::StPlaying), Color::Accent),
    };
    s.text(rect(x + 4, 16, (WIDTH - 20 - x - 4).max(60), 28), status, 12, color, Align::Right);
    s.line(0, 56, WIDTH, 56, Color::Line);
    s.line(20, 56, 220, 56, Color::Accent);

    match m.tab {
        Tab::Control => control(&mut s, m),
        Tab::Settings => settings(&mut s, m),
        Tab::Apps => apps(&mut s, m),
        Tab::Support => support(&mut s, m),
        Tab::Contact => contact(&mut s, m),
    }

    // Rodape
    s.line(0, 520, WIDTH, 520, Color::Line);
    s.text(rect(20, 528, 204, 24), format!("{} {AUTHOR}", s.t(S::CreatedBy)), 13, Color::Dim, Align::Left);
    s.button(rect(228, 527, 112, 26), s.t(S::BtnSite), false, Action::OpenSite);
    s.button(rect(346, 527, 112, 26), s.t(S::BtnDiag), false, Action::OpenLog);
    if let Some(v) = &m.new_version {
        let label = fmt(s.t(S::BtnDownload), &[v]);
        s.button(rect(584, 527, 176, 26), &label, true, Action::OpenUpdate);
    } else {
        // Convite discreto: um link no rodape, nunca uma janela por cima do app.
        let link = rect(476, 527, 284, 26);
        s.bolt(470, 531, Color::Accent);
        s.text(rect(490, 527, 270, 26), s.t(S::FooterPromo), 13, Color::Dim, Align::Left);
        s.hits.push((link, Action::ShowTab(Tab::Apps)));
    }

    if m.news {
        news(&mut s);
    }
    s
}

fn control(s: &mut Scene, m: &Model) {
    // Coluna esquerda: previa e controles
    let preview = rect(20, 72, 420, 236);
    s.fill(preview, Color::Panel);
    s.draws.push(Draw::Preview(rect(24, 76, 412, 228)));
    s.brackets(preview, 18, Color::Accent);
    if let (Some(why), false) = (&m.paused, m.video.is_empty()) {
        // O motivo da pausa fica sobre a miniatura, no canto.
        let chip = rect(24, 282, 300, 22);
        s.fill(chip, Color::Back);
        s.text(rect(30, 282, 290, 22), format!("{}: {why}", s.t(S::StPaused)), 12, Color::Warn, Align::Left);
    }
    let name = if m.video.is_empty() { s.t(S::DropHint) } else { &m.video_name };
    s.text(rect(20, 314, 420, 22), name, 14, Color::Text, Align::Center);

    s.button(rect(20, 342, 196, 36), s.t(S::BtnChoose), true, Action::Choose);
    let pause = if m.manual_pause { s.t(S::BtnResume) } else { s.t(S::BtnPause) };
    s.button(rect(224, 342, 104, 36), pause, m.manual_pause, Action::TogglePause);
    s.button(rect(336, 342, 104, 36), s.t(S::BtnRemove), false, Action::RemoveVideo);

    s.button(rect(20, 390, 120, 32), if m.muted { s.t(S::SoundOff) } else { s.t(S::SoundOn) }, !m.muted, Action::ToggleSound);
    let slider = rect(154, 390, 232, 32);
    s.fill(rect(154, 404, 232, 4), Color::Line);
    let filled = 232 * m.volume.min(100) as i32 / 100;
    s.fill(rect(154, 404, filled, 4), if m.muted { Color::Dim } else { Color::Accent });
    s.fill(rect((154 + filled - 4).clamp(154, 378), 396, 8, 20), if m.muted { Color::Dim } else { Color::Accent });
    s.hits.push((slider, Action::Volume));
    s.text(rect(392, 394, 48, 24), format!("{}%", m.volume), 14, Color::Dim, Align::Right);

    s.section(20, 434, 420, s.t(S::SecFit));
    for (i, (key, fit)) in
        [(S::FitCover, Fit::Cover), (S::FitContain, Fit::Contain), (S::FitStretch, Fit::Stretch)].into_iter().enumerate()
    {
        s.button(rect(20 + i as i32 * 142, 464, 136, 32), s.t(key), m.fit == Some(fit), Action::SetFit(fit));
    }

    // Formato ideal e onde baixar mais videos
    s.text(rect(20, 499, 232, 18), s.t(S::FitHint), 12, Color::Dim, Align::Left);
    let more = rect(256, 498, 184, 19);
    s.text(more, s.t(S::FitMore), 12, Color::Accent, Align::Right);
    s.hits.push((more, Action::OpenMotionBgs));

    // Coluna direita: biblioteca, troca automatica e opcoes
    s.section(464, 68, 296, s.t(S::SecRecent));
    if m.recents.is_empty() {
        s.text(rect(464, 96, 296, 24), s.t(S::RecentEmpty), 13, Color::Dim, Align::Left);
    }
    let total = m.recents.len();
    let start = m.scroll.min(total.saturating_sub(VISIBLE_RECENTS));
    if total > VISIBLE_RECENTS {
        let shown = format!("{}-{} / {total}", start + 1, start + VISIBLE_RECENTS);
        s.text(rect(616, 68, 82, 20), shown, 12, Color::Dim, Align::Right);
        for (x, up) in [(704, true), (734, false)] {
            let button = rect(x, 68, 26, 20);
            s.fill(button, Color::Panel);
            let (tip, base) = if up { (74, 82) } else { (82, 74) };
            let color = if up && start == 0 || !up && start + VISIBLE_RECENTS >= total { Color::Line } else { Color::Accent };
            s.line(x + 7, base, x + 13, tip, color);
            s.line(x + 13, tip, x + 20, base + if up { 1 } else { -1 }, color);
            s.hits.push((button, Action::ScrollRecents(up)));
        }
    }
    for (i, (index, name)) in m.recents.iter().enumerate().skip(start).take(VISIBLE_RECENTS).enumerate() {
        let row = rect(464, 96 + i as i32 * 27, 266, 24);
        let current = m.current_recent == Some(index);
        s.fill(row, if current { Color::AccentDark } else { Color::Panel });
        if current {
            s.fill(rect(row.left, row.top, 3, 24), Color::Accent);
        }
        s.text(rect(row.left + 10, row.top, 250, 24), name.clone(), 13, if current { Color::Accent } else { Color::Text }, Align::Left);
        s.hits.push((row, Action::Recent(index)));
        let remove = rect(734, row.top, 26, 24);
        s.text(remove, "\u{d7}", 16, Color::Dim, Align::Center);
        s.hits.push((remove, Action::ForgetRecent(index)));
    }

    s.section(464, 262, 296, s.t(S::SecRotate));
    s.button(rect(464, 292, 130, 28), s.t(S::PickFolder), false, Action::PickFolder);
    let folder = if m.folder_name.is_empty() { s.t(S::NoFolder) } else { &m.folder_name };
    s.text(rect(604, 292, 128, 28), folder, 13, Color::Dim, Align::Left);
    if !m.folder_name.is_empty() {
        let clear = rect(734, 292, 26, 28);
        s.text(clear, "\u{d7}", 16, Color::Dim, Align::Center);
        s.hits.push((clear, Action::ForgetFolder));
    }
    for (i, minutes) in ROTATE_CHOICES.into_iter().enumerate() {
        let label = if minutes == 0 { s.t(S::No).to_string() } else { format!("{minutes} min") };
        s.button(rect(464 + i as i32 * 60, 328, 56, 28), &label, m.rotate_min == minutes, Action::Rotate(minutes));
    }

    s.section(464, 366, 296, s.t(S::SecOptions));
    s.toggle(464, 394, 296, s.t(S::OptCovered), m.pause_covered, Action::ToggleCovered);
    s.toggle(464, 423, 296, s.t(S::OptBattery), m.pause_battery, Action::ToggleBattery);
    s.toggle(464, 452, 296, s.t(S::OptAutostart), m.autostart, Action::ToggleAutostart);
    s.toggle(464, 481, 296, s.t(S::OptUpdates), m.check_updates, Action::ToggleUpdates);
}

fn settings(s: &mut Scene, m: &Model) {
    // Idioma: automatico + um botao por idioma
    s.section(20, 68, 740, s.t(S::SetLang));
    s.button(rect(20, 100, 116, 32), s.t(S::LangAuto), m.lang_choice.is_none(), Action::SetLang(None));
    for (i, lang) in Lang::ALL.into_iter().enumerate() {
        let r = rect(144 + i as i32 * 124, 100, 116, 32);
        s.button(r, lang.name(), m.lang_choice == Some(lang), Action::SetLang(Some(lang)));
    }

    // Tema
    s.section(20, 150, 740, s.t(S::SetTheme));
    for (i, (key, mode)) in
        [(S::ThemeDark, Mode::Dark), (S::ThemeBlack, Mode::Black), (S::ThemeLight, Mode::Light)].into_iter().enumerate()
    {
        s.button(rect(20 + i as i32 * 148, 182, 140, 32), s.t(key), m.theme.mode == mode, Action::SetTheme(mode));
    }

    // Cor de destaque
    s.section(20, 232, 740, s.t(S::SetAccent));
    for (i, color) in PRESETS.into_iter().enumerate() {
        let r = rect(20 + i as i32 * 48, 266, 40, 32);
        s.fill(r, Color::Rgb(color));
        if m.theme.accent == color {
            s.brackets(rect(r.left - 4, r.top - 4, 48, 40), 8, Color::Text);
        }
        s.hits.push((r, Action::SetAccent(color)));
    }
    let custom = !PRESETS.contains(&m.theme.accent);
    s.button(rect(412, 266, 170, 32), s.t(S::AccentCustom), custom, Action::PickColor);
    s.button(rect(590, 266, 170, 32), s.t(S::ResetColors), false, Action::ResetColors);

    // Amostra ao vivo da cor escolhida
    let sample = rect(20, 316, 740, 44);
    s.fill(sample, Color::Panel);
    s.fill(rect(sample.left, sample.top, 4, 44), Color::Accent);
    s.text(rect(36, 316, 420, 44), "VIDEODESK", 20, Color::Accent, Align::Left);
    s.text(rect(300, 316, 440, 44), s.t(S::SetNote), 13, Color::Dim, Align::Right);

    // Novidades do criador
    s.section(20, 384, 740, s.t(S::SetNews));
    s.toggle(20, 414, 740, s.t(S::OptNews), m.news_enabled, Action::ToggleNews);

    // A dica do formato ideal tambem fica aqui.
    s.section(20, 456, 740, s.t(S::SecFit));
    s.text(rect(20, 486, 480, 20), s.t(S::FitHint), 13, Color::Dim, Align::Left);
    let more = rect(520, 486, 240, 20);
    s.text(more, s.t(S::FitMore), 13, Color::Accent, Align::Right);
    s.hits.push((more, Action::OpenMotionBgs));
}

fn apps(s: &mut Scene, _m: &Model) {
    s.text(rect(0, 68, WIDTH, 30), s.t(S::AppsTitle), 22, Color::Text, Align::Center);
    s.text(rect(0, 100, WIDTH, 22), s.t(S::AppsSub), 14, Color::Dim, Align::Center);

    let cards = [
        (40, "LiguePC", s.t(S::LigueLine), s.t(S::LigueNote), LIGUEPC_URL, S::BtnOpenSite, Action::OpenLiguePc, true),
        (400, "Jarvis", s.t(S::JarvisLine), s.t(S::JarvisNote), JARVIS_URL, S::BtnOpenGithub, Action::OpenJarvis, false),
    ];
    for (x, name, tagline, note, url, button, action, bolt) in cards {
        let card = rect(x, 140, 340, 250);
        s.fill(card, Color::Panel);
        s.brackets(card, 16, Color::Accent);
        let mut left = x + 22;
        if bolt {
            s.bolt(left, 160, Color::Accent);
            left += 22;
        }
        s.text(rect(left, 154, x + 320 - left, 30), name, 22, Color::Accent, Align::Left);
        s.text(rect(x + 22, 192, 296, 24), tagline, 15, Color::Text, Align::Left);
        for (i, line) in wrap(note, 42).into_iter().take(4).enumerate() {
            s.text(rect(x + 22, 222 + i as i32 * 19, 296, 19), line, 13, Color::Dim, Align::Left);
        }
        s.text(rect(x + 22, 302, 296, 20), url.trim_start_matches("https://"), 12, Color::Accent, Align::Left);
        s.line(x + 22, 328, x + 318, 328, Color::Line);
        s.button(rect(x + 22, 340, 296, 36), s.t(button), true, action);
    }
    s.button(rect(240, 412, 300, 34), s.t(S::AppsAll), false, Action::OpenCreator);
}

fn support(s: &mut Scene, m: &Model) {
    s.text(rect(0, 64, WIDTH, 30), s.t(S::SupTitle), 22, Color::Text, Align::Center);
    s.text(rect(0, 96, WIDTH, 22), s.t(S::SupSub), 14, Color::Dim, Align::Center);

    // Duas colunas: PIX (Brasil) e PayPal (qualquer pais).
    let copied = |a: Action, label: &'static str| if m.copied == Some(a) { t(m.lang, S::Copied) } else { label };
    for (col, (title, qr, side, hint, key_text, key_size)) in [
        (s.t(S::SupPixName), &PIX_QR[..], 4, s.t(S::SupPixHint), PIX_KEY, 14),
        ("PayPal", &PAYPAL_QR[..], 6, s.t(S::SupPaypalHint), PAYPAL_SHORT, 13),
    ]
    .into_iter()
    .enumerate()
    {
        let left = 25 + col as i32 * 390;
        let center = left + 170;
        s.text(rect(left, 124, 340, 24), title, 17, Color::Accent, Align::Center);

        // QR preto sobre branco, com margem, para a camera ler sem falhas.
        let modules = qr.len() as i32;
        let size = side * (modules + 6);
        let (qx, qy) = (center - size / 2, 156);
        s.brackets(rect(qx - 10, qy - 4, size + 20, size + 8), 22, Color::Accent);
        s.fill(rect(qx, qy, size, size), Color::White);
        for (row, line) in qr.iter().enumerate() {
            for (c, bit) in line.bytes().enumerate() {
                if bit == b'1' {
                    let (x, y) = (qx + (c as i32 + 3) * side, qy + (row as i32 + 3) * side);
                    s.fill(rect(x, y, side, side), Color::Black);
                }
            }
        }

        s.text(rect(left, 374, 340, 20), hint, 13, Color::Dim, Align::Center);
        let key = rect(left, 398, 340, 28);
        s.fill(key, Color::Panel);
        s.chamfer(key, 8, Color::Line);
        s.text(key, key_text, key_size, Color::Text, Align::Center);
        let (first, second) = if col == 0 {
            (
                (copied(Action::CopyKey, s.t(S::CopyPixKey)), Action::CopyKey),
                (copied(Action::CopyCode, s.t(S::CopyPixCode)), Action::CopyCode),
            )
        } else {
            ((s.t(S::OpenPaypal), Action::OpenPaypal), (copied(Action::CopyPaypal, s.t(S::CopyLink)), Action::CopyPaypal))
        };
        s.button(rect(left, 436, 166, 34), first.0, true, first.1);
        s.button(rect(left + 174, 436, 166, 34), second.0, false, second.1);
    }
    s.text(rect(0, 482, WIDTH, 24), s.t(S::SupFoot), 14, Color::Dim, Align::Center);
}

fn contact(s: &mut Scene, m: &Model) {
    s.text(rect(0, 92, WIDTH, 30), s.t(S::ContactTitle), 22, Color::Text, Align::Center);
    s.text(rect(0, 126, WIDTH, 22), s.t(S::ContactSub), 15, Color::Dim, Align::Center);

    let card = rect(190, 170, 400, 56);
    s.fill(card, Color::Panel);
    s.brackets(card, 14, Color::Accent);
    s.text(card, EMAIL, 22, Color::Accent, Align::Center);

    s.button(rect(190, 244, 400, 38), s.t(S::BtnGmail), true, Action::Gmail);
    s.button(rect(190, 292, 196, 38), s.t(S::BtnMailApp), false, Action::MailApp);
    let copy = if m.copied == Some(Action::CopyEmail) { s.t(S::Copied) } else { s.t(S::BtnCopyEmail) };
    s.button(rect(394, 292, 196, 38), copy, false, Action::CopyEmail);
    if m.has_repo {
        s.button(rect(190, 340, 400, 38), s.t(S::BtnGithub), false, Action::GitHubIssue);
    }
    s.text(rect(0, 410, WIDTH, 22), s.t(S::ContactHint), 14, Color::Dim, Align::Center);
}

/// Cartao unico depois de uma atualizacao. Fecha com um clique, com Esc ou para sempre.
fn news(s: &mut Scene) {
    let card = rect(160, 120, 460, 270);
    s.fill(rect(card.left - 8, card.top - 8, 476, 286), Color::Back);
    s.fill(card, Color::Panel);
    s.bg = Color::Panel;
    s.brackets(card, 20, Color::Accent);
    s.hits.clear();

    s.text(rect(184, 134, 412, 18), s.t(S::NewsBadge), 12, Color::Accent, Align::Left);
    s.bolt(184, 164, Color::Accent);
    s.text(rect(206, 158, 390, 30), "LiguePC", 24, Color::Text, Align::Left);
    s.text(rect(184, 194, 412, 22), s.t(S::FooterPromo), 15, Color::Accent, Align::Left);
    for (i, line) in wrap(s.t(S::NewsText), 56).into_iter().take(3).enumerate() {
        s.text(rect(184, 224 + i as i32 * 20, 412, 20), line, 13, Color::Dim, Align::Left);
    }
    s.button(rect(184, 296, 200, 34), s.t(S::NewsOpen), true, Action::NewsOpen);
    s.button(rect(396, 296, 200, 34), s.t(S::NewsApps), false, Action::NewsApps);
    s.button_sized(rect(184, 342, 220, 30), s.t(S::NewsNever), 13, false, Action::NewsNever);
    s.button_sized(rect(476, 342, 120, 30), s.t(S::NewsClose), 13, false, Action::NewsClose);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(tab: Tab) -> Model {
        Model {
            tab,
            version: "1.6.2".into(),
            has_repo: true,
            video: r"C:\v\olhos.mp4".into(),
            video_name: "olhos.mp4".into(),
            paused: Some("janela maximizada".into()),
            volume: 60,
            fit: Some(Fit::Cover),
            recents: (1..=11).map(|i| format!("video de exemplo numero {i}.mp4")).collect(),
            current_recent: Some(0),
            folder_name: "Animados".into(),
            rotate_min: 15,
            pause_covered: true,
            autostart: true,
            check_updates: true,
            new_version: Some("1.7.0".into()),
            news_enabled: true,
            ..Model::default()
        }
    }

    fn variants() -> Vec<Model> {
        let mut all = Vec::new();
        for tab in [Tab::Control, Tab::Settings, Tab::Apps, Tab::Support, Tab::Contact] {
            for lang in Lang::ALL {
                for with_news in [false, true] {
                    for new_version in [None, Some("1.7.0".to_string())] {
                        let mut m = sample(tab);
                        m.lang = lang;
                        m.news = with_news;
                        m.new_version = new_version;
                        all.push(m);
                    }
                }
            }
        }
        all
    }

    #[test]
    fn clickable_areas_stay_inside_and_never_overlap() {
        for m in variants() {
            let hits = build(&m).hits;
            for (i, (a, what)) in hits.iter().enumerate() {
                assert!(
                    a.left >= 0 && a.top >= 0 && a.right <= WIDTH && a.bottom <= HEIGHT,
                    "{what:?} fora ({:?}, {:?}, news={})", m.tab, m.lang, m.news
                );
                for (b, other) in &hits[i + 1..] {
                    let apart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
                    assert!(apart, "{what:?} sobrepoe {other:?} ({:?}, {:?}, news={})", m.tab, m.lang, m.news);
                }
            }
        }
    }

    #[test]
    fn news_card_blocks_everything_behind_it() {
        let mut m = sample(Tab::Control);
        m.news = true;
        let hits = build(&m).hits;
        assert_eq!(hits.len(), 4);
        assert!(hits.iter().all(|(_, a)| matches!(a, Action::NewsOpen | Action::NewsApps | Action::NewsClose | Action::NewsNever)));
        m.news = false;
        assert!(build(&m).hits.len() > 10);
    }

    #[test]
    fn no_ad_is_drawn_unless_the_card_is_open() {
        // Fora do cartao, so o link pequeno do rodape e a aba Apps falam do LiguePC.
        let scene = build(&sample(Tab::Control));
        let banner = scene.draws.iter().any(|d| matches!(d, Draw::Text { text, .. } if text == "LiguePC"));
        assert!(!banner);
    }

    #[test]
    fn long_list_scrolls_and_keeps_the_real_index() {
        let mut m = sample(Tab::Control);
        m.scroll = 99;
        let hits: Vec<Action> = build(&m).hits.into_iter().map(|h| h.1).collect();
        assert!(hits.contains(&Action::Recent(10)) && !hits.contains(&Action::Recent(4)));
        assert!(hits.contains(&Action::ScrollRecents(true)) && hits.contains(&Action::OpenMotionBgs));
    }

    #[test]
    fn support_tab_offers_pix_and_paypal() {
        let hits: Vec<Action> = build(&sample(Tab::Support)).hits.into_iter().map(|h| h.1).collect();
        for a in [Action::CopyKey, Action::CopyCode, Action::OpenPaypal, Action::CopyPaypal] {
            assert!(hits.contains(&a), "{a:?} faltando");
        }
    }

    #[test]
    fn footer_link_opens_the_apps_tab_and_yields_to_the_update_button() {
        let mut m = sample(Tab::Control);
        m.new_version = None;
        assert!(build(&m).hits.iter().any(|h| h.1 == Action::ShowTab(Tab::Apps) && h.0.top == 527));
        m.new_version = Some("1.7.0".into());
        let hits = build(&m).hits;
        assert!(hits.iter().any(|h| h.1 == Action::OpenUpdate));
        assert!(!hits.iter().any(|h| h.1 == Action::ShowTab(Tab::Apps) && h.0.top == 527));
    }

    #[test]
    fn settings_marks_the_current_choices() {
        let mut m = sample(Tab::Settings);
        m.lang_choice = Some(Lang::En);
        m.theme = Theme { mode: Mode::Light, accent: 0xFF8A3D };
        let scene = build(&m);
        let hits: Vec<Action> = scene.hits.iter().map(|h| h.1).collect();
        assert!(hits.contains(&Action::SetLang(None)) && hits.contains(&Action::SetLang(Some(Lang::De))));
        assert!(hits.contains(&Action::SetTheme(Mode::Black)) && hits.contains(&Action::SetAccent(PRESETS[0])));
        assert!(hits.contains(&Action::PickColor) && hits.contains(&Action::ResetColors) && hits.contains(&Action::ToggleNews));
    }

    /// QR do PayPal: tamanho e quadrados de localizacao (cantos) no lugar certo.
    #[test]
    fn paypal_qr_is_well_formed() {
        assert!(PAYPAL_QR.iter().all(|r| r.len() == PAYPAL_QR.len() && r.bytes().all(|b| b == b'0' || b == b'1')));
        let n = PAYPAL_QR.len();
        for (r0, c0) in [(0, 0), (0, n - 7), (n - 7, 0)] {
            for i in 0..7 {
                for j in 0..7 {
                    let edge = i == 0 || i == 6 || j == 0 || j == 6;
                    let core = (2..=4).contains(&i) && (2..=4).contains(&j);
                    assert_eq!(PAYPAL_QR[r0 + i].as_bytes()[c0 + j] == b'1', edge || core);
                }
            }
        }
    }

    /// Gera previas em SVG quando a variavel HUD_SVG aponta para uma pasta.
    #[test]
    fn export_preview() {
        let Ok(dir) = std::env::var("HUD_SVG") else { return };
        let esc = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let cases: [(&str, Tab, Lang, Mode, u32, bool); 9] = [
            ("painel", Tab::Control, Lang::Pt, Mode::Black, PRESETS[0], false),
            ("apoiar", Tab::Support, Lang::Pt, Mode::Black, PRESETS[0], false),
            ("contato", Tab::Contact, Lang::Pt, Mode::Black, PRESETS[0], false),
            ("ajustes", Tab::Settings, Lang::Pt, Mode::Black, PRESETS[0], false),
            ("apps", Tab::Apps, Lang::Pt, Mode::Black, PRESETS[0], false),
            ("novidades", Tab::Control, Lang::Pt, Mode::Black, PRESETS[0], true),
            ("painel-en-claro", Tab::Control, Lang::En, Mode::Light, PRESETS[2], false),
            ("apoiar-fr-verde", Tab::Support, Lang::Fr, Mode::Black, PRESETS[1], false),
            ("painel-de-roxo", Tab::Control, Lang::De, Mode::Dark, PRESETS[3], false),
        ];
        for (name, tab, lang, mode, accent, with_news) in cases {
            let mut out = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" font-family="Bahnschrift, 'DejaVu Sans Condensed', sans-serif">"#);
            let mut model = sample(tab);
            // A imagem da documentacao mostra o uso normal, sem avisos.
            model.new_version = None;
            model.paused = None;
            model.lang = lang;
            model.lang_choice = None;
            model.theme = Theme { mode, accent };
            model.news = with_news;
            model.recents = crate::author::BUNDLED_VIDEOS.iter().map(|v| v.0.to_string()).collect();
            model.video_name = "samurai.mp4".into();
            model.current_recent = Some(5);
            model.folder_name = "videos".into();
            model.pause_covered = false;
            model.pause_battery = true;
            model.muted = true;
            let scene = build(&model);
            let th = scene.theme;
            for d in scene.draws {
                match d {
                    Draw::Fill(r, c) => out += &format!(r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#{:06x}"/>"##, r.left, r.top, r.right - r.left, r.bottom - r.top, c.rgb(th)),
                    Draw::Line(a, b, x, y, c) => out += &format!(r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#{:06x}"/>"##, a as f32 + 0.5, b as f32 + 0.5, x as f32 + 0.5, y as f32 + 0.5, c.rgb(th)),
                    Draw::Text { r, text, size, color, align } => {
                        let (x, anchor) = match align {
                            Align::Left => (r.left, "start"),
                            Align::Center => ((r.left + r.right) / 2, "middle"),
                            Align::Right => (r.right, "end"),
                        };
                        out += &format!(r##"<text x="{x}" y="{}" font-size="{size}" text-anchor="{anchor}" dominant-baseline="central" fill="#{:06x}">{}</text>"##, (r.top + r.bottom) / 2, color.rgb(th), esc(&text));
                    }
                    Draw::Preview(r) => out += &format!(r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#000"/><circle cx="170" cy="180" r="34" fill="#eee"/><circle cx="290" cy="180" r="34" fill="#eee"/>"##, r.left, r.top, r.right - r.left, r.bottom - r.top),
                }
            }
            out += "</svg>";
            std::fs::write(format!("{dir}/{name}.svg"), out).unwrap();
        }
    }
}
