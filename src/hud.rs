//! Painel em estilo HUD. Aqui so se decide O QUE desenhar e onde se pode clicar;
//! quem pinta e `panel.rs` (Windows). Assim o desenho pode ser conferido em testes.

use crate::author::{AUTHOR, EMAIL, PIX_KEY, PIX_QR};
use crate::logic::{Fit, Rect, ROTATE_CHOICES};

pub const WIDTH: i32 = 780;
pub const HEIGHT: i32 = 560;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Back,
    Panel,
    Line,
    Cyan,
    CyanDark,
    Text,
    Dim,
    Amber,
    White,
    Black,
}

impl Color {
    /// 0xRRGGBB
    pub fn rgb(self) -> u32 {
        match self {
            Color::Back => 0x060A13,
            Color::Panel => 0x0B1424,
            Color::Line => 0x17395A,
            Color::Cyan => 0x00E5FF,
            Color::CyanDark => 0x06485C,
            Color::Text => 0xDDF6FF,
            Color::Dim => 0x6F93AD,
            Color::Amber => 0xFFB547,
            Color::White => 0xFFFFFF,
            Color::Black => 0x000000,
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
}

/// Tudo o que o painel precisa saber para se desenhar.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Model {
    pub tab: Tab,
    pub version: String,
    /// Caminho completo (usado para a miniatura).
    pub video: String,
    pub video_name: String,
    /// Motivo da pausa, se houver.
    pub paused: Option<String>,
    pub manual_pause: bool,
    pub muted: bool,
    pub volume: u32,
    pub fit: Option<Fit>,
    pub recents: Vec<String>,
    pub current_recent: Option<usize>,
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
}

#[derive(Default)]
pub struct Scene {
    pub draws: Vec<Draw>,
    pub hits: Vec<(Rect, Action)>,
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { left: x, top: y, right: x + w, bottom: y + h }
}

impl Scene {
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
        // Apaga os dois cantos cortados.
        for i in 0..cut {
            self.line(l, t + i, l + cut - i, t, Color::Back);
            self.line(rr - i, b, rr + 1, b - i - 1, Color::Back);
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

    fn section(&mut self, x: i32, y: i32, w: i32, title: &str) {
        self.fill(rect(x, y + 4, 3, 12), Color::Cyan);
        self.text(rect(x + 10, y, w - 10, 20), title, 13, Color::Cyan, Align::Left);
        self.line(x, y + 22, x + w, y + 22, Color::Line);
    }

    fn button(&mut self, r: Rect, label: &str, active: bool, action: Action) {
        self.fill(r, if active { Color::CyanDark } else { Color::Panel });
        self.chamfer(r, 8, if active { Color::Cyan } else { Color::Line });
        self.text(r, label, 14, if active { Color::Cyan } else { Color::Text }, Align::Center);
        self.hits.push((r, action));
    }

    /// Chave liga/desliga com o rotulo ao lado.
    fn toggle(&mut self, x: i32, y: i32, w: i32, label: &str, on: bool, action: Action) {
        let track = rect(x, y + 5, 34, 16);
        self.fill(track, if on { Color::CyanDark } else { Color::Panel });
        self.chamfer(track, 4, if on { Color::Cyan } else { Color::Line });
        let knob = if on { x + 20 } else { x + 3 };
        self.fill(rect(knob, y + 8, 11, 10), if on { Color::Cyan } else { Color::Dim });
        self.text(rect(x + 44, y, w - 44, 26), label, 14, Color::Text, Align::Left);
        self.hits.push((rect(x, y, w, 26), action));
    }
}

pub fn build(m: &Model) -> Scene {
    let mut s = Scene::default();
    s.fill(rect(0, 0, WIDTH, HEIGHT), Color::Back);

    // Cabecalho
    s.text(rect(20, 10, 180, 34), "VIDEODESK", 28, Color::Cyan, Align::Left);
    s.text(rect(200, 22, 60, 18), format!("v{}", m.version), 12, Color::Dim, Align::Left);
    for (i, (label, tab)) in
        [("PAINEL", Tab::Control), ("APOIAR", Tab::Support), ("CONTATO", Tab::Contact)].into_iter().enumerate()
    {
        s.button(rect(252 + i as i32 * 94, 16, 88, 28), label, m.tab == tab, Action::ShowTab(tab));
    }
    let (status, color) = match (&m.paused, m.video.is_empty()) {
        (_, true) => ("SEM V\u{cd}DEO".to_string(), Color::Dim),
        (Some(why), _) => (format!("PAUSADO: {}", why.to_uppercase()), Color::Amber),
        (None, _) => ("REPRODUZINDO".to_string(), Color::Cyan),
    };
    s.text(rect(536, 16, 224, 28), status, 14, color, Align::Right);
    s.line(0, 56, WIDTH, 56, Color::Line);
    s.line(20, 56, 220, 56, Color::Cyan);

    match m.tab {
        Tab::Control => control(&mut s, m),
        Tab::Support => support(&mut s, m),
        Tab::Contact => contact(&mut s, m),
    }

    // Rodape
    s.line(0, 520, WIDTH, 520, Color::Line);
    s.text(rect(20, 528, 250, 24), format!("Criado por {AUTHOR}"), 13, Color::Dim, Align::Left);
    s.button(rect(274, 527, 120, 26), "Meu site", false, Action::OpenSite);
    s.button(rect(402, 527, 120, 26), "Diagn\u{f3}stico", false, Action::OpenLog);
    if let Some(v) = &m.new_version {
        s.button(rect(540, 527, 220, 26), &format!("Baixar vers\u{e3}o {v}"), true, Action::OpenUpdate);
    }
    s
}

fn control(s: &mut Scene, m: &Model) {
    // Coluna esquerda: previa e controles
    let preview = rect(20, 72, 420, 236);
    s.fill(preview, Color::Panel);
    s.draws.push(Draw::Preview(rect(24, 76, 412, 228)));
    s.brackets(preview, 18, Color::Cyan);
    let name = if m.video.is_empty() { "Arraste um v\u{ed}deo ou GIF para esta janela" } else { &m.video_name };
    s.text(rect(20, 314, 420, 22), name, 14, Color::Text, Align::Center);

    s.button(rect(20, 342, 196, 36), "ESCOLHER V\u{cd}DEO", true, Action::Choose);
    let pause = if m.manual_pause { "CONTINUAR" } else { "PAUSAR" };
    s.button(rect(224, 342, 104, 36), pause, m.manual_pause, Action::TogglePause);
    s.button(rect(336, 342, 104, 36), "REMOVER", false, Action::RemoveVideo);

    s.button(rect(20, 390, 120, 32), if m.muted { "SOM: OFF" } else { "SOM: ON" }, !m.muted, Action::ToggleSound);
    let slider = rect(154, 390, 232, 32);
    s.fill(rect(154, 404, 232, 4), Color::Line);
    let filled = 232 * m.volume.min(100) as i32 / 100;
    s.fill(rect(154, 404, filled, 4), if m.muted { Color::Dim } else { Color::Cyan });
    s.fill(rect((154 + filled - 4).clamp(154, 378), 396, 8, 20), if m.muted { Color::Dim } else { Color::Cyan });
    s.hits.push((slider, Action::Volume));
    s.text(rect(392, 394, 48, 24), format!("{}%", m.volume), 14, Color::Dim, Align::Right);

    s.section(20, 434, 420, "AJUSTE NA TELA");
    for (i, (label, fit)) in
        [("Preencher", Fit::Cover), ("Mostrar inteiro", Fit::Contain), ("Esticar", Fit::Stretch)]
            .into_iter()
            .enumerate()
    {
        s.button(rect(20 + i as i32 * 142, 464, 136, 32), label, m.fit == Some(fit), Action::SetFit(fit));
    }

    // Coluna direita: biblioteca, troca automatica e opcoes
    s.section(464, 68, 296, "MEUS V\u{cd}DEOS");
    if m.recents.is_empty() {
        s.text(rect(464, 96, 296, 24), "Os v\u{ed}deos usados aparecem aqui.", 13, Color::Dim, Align::Left);
    }
    for (i, name) in m.recents.iter().take(6).enumerate() {
        let row = rect(464, 96 + i as i32 * 27, 266, 24);
        let current = m.current_recent == Some(i);
        s.fill(row, if current { Color::CyanDark } else { Color::Panel });
        if current {
            s.fill(rect(row.left, row.top, 3, 24), Color::Cyan);
        }
        s.text(rect(row.left + 10, row.top, 250, 24), name.clone(), 13, if current { Color::Cyan } else { Color::Text }, Align::Left);
        s.hits.push((row, Action::Recent(i)));
        let remove = rect(734, row.top, 26, 24);
        s.text(remove, "\u{d7}", 16, Color::Dim, Align::Center);
        s.hits.push((remove, Action::ForgetRecent(i)));
    }

    s.section(464, 262, 296, "TROCA AUTOM\u{c1}TICA");
    s.button(rect(464, 292, 130, 28), "Escolher pasta", false, Action::PickFolder);
    let folder = if m.folder_name.is_empty() { "nenhuma pasta" } else { &m.folder_name };
    s.text(rect(604, 292, 156, 28), folder, 13, Color::Dim, Align::Left);
    for (i, minutes) in ROTATE_CHOICES.into_iter().enumerate() {
        let label = if minutes == 0 { "N\u{e3}o".to_string() } else { format!("{minutes} min") };
        s.button(rect(464 + i as i32 * 60, 328, 56, 28), &label, m.rotate_min == minutes, Action::Rotate(minutes));
    }

    s.section(464, 366, 296, "OP\u{c7}\u{d5}ES");
    s.toggle(464, 394, 296, "Pausar com janela maximizada", m.pause_covered, Action::ToggleCovered);
    s.toggle(464, 423, 296, "Pausar na bateria", m.pause_battery, Action::ToggleBattery);
    s.toggle(464, 452, 296, "Iniciar com o Windows", m.autostart, Action::ToggleAutostart);
    s.toggle(464, 481, 296, "Avisar sobre vers\u{e3}o nova", m.check_updates, Action::ToggleUpdates);
}

fn support(s: &mut Scene, m: &Model) {
    s.text(rect(0, 70, WIDTH, 30), "Gostou? O VideoDesk \u{e9} gratuito.", 22, Color::Text, Align::Center);
    s.text(rect(0, 102, WIDTH, 22), "Apoie o criador com um PIX de qualquer valor.", 15, Color::Dim, Align::Center);

    // QR preto sobre branco, com margem, para a camera ler sem falhas.
    let modules = PIX_QR.len() as i32;
    let side = 5;
    let size = side * (modules + 6);
    let (left, top) = ((WIDTH - size) / 2, 134);
    s.brackets(rect(left - 10, top - 4, size + 20, size + 8), 22, Color::Cyan);
    s.fill(rect(left, top, size, size), Color::White);
    for (row, line) in PIX_QR.iter().enumerate() {
        for (col, bit) in line.bytes().enumerate() {
            if bit == b'1' {
                let (x, y) = (left + (col as i32 + 3) * side, top + (row as i32 + 3) * side);
                s.fill(rect(x, y, side, side), Color::Black);
            }
        }
    }

    s.text(rect(0, 412, WIDTH, 20), "Aponte a c\u{e2}mera do app do banco e informe o valor", 13, Color::Dim, Align::Center);
    let key = rect(200, 436, 380, 28);
    s.fill(key, Color::Panel);
    s.chamfer(key, 8, Color::Line);
    s.text(key, PIX_KEY, 14, Color::Text, Align::Center);
    let copied = |a: Action, label: &'static str| if m.copied == Some(a) { "Copiado \u{2713}" } else { label };
    s.button(rect(200, 474, 186, 34), copied(Action::CopyKey, "Copiar chave PIX"), true, Action::CopyKey);
    s.button(rect(394, 474, 186, 34), copied(Action::CopyCode, "Copiar copia e cola"), false, Action::CopyCode);
}

fn contact(s: &mut Scene, m: &Model) {
    s.text(rect(0, 92, WIDTH, 30), "Achou um problema ou tem uma ideia?", 22, Color::Text, Align::Center);
    s.text(rect(0, 126, WIDTH, 22), "Relate um bug ou sugira uma melhoria. Sua mensagem ajuda o VideoDesk a evoluir.", 15, Color::Dim, Align::Center);

    let card = rect(190, 170, 400, 56);
    s.fill(card, Color::Panel);
    s.brackets(card, 14, Color::Cyan);
    s.text(card, EMAIL, 22, Color::Cyan, Align::Center);

    s.button(rect(190, 244, 400, 38), "Escrever pelo Gmail (no navegador)", true, Action::Gmail);
    s.button(rect(190, 292, 196, 38), "Programa de e-mail", false, Action::MailApp);
    let copy = if m.copied == Some(Action::CopyEmail) { "Copiado \u{2713}" } else { "Copiar e-mail" };
    s.button(rect(394, 292, 196, 38), copy, false, Action::CopyEmail);
    if m.has_repo {
        s.button(rect(190, 340, 400, 38), "Relatar no GitHub", false, Action::GitHubIssue);
    }
    s.text(rect(0, 410, WIDTH, 22), "Se for um erro, conte o que voc\u{ea} fez e anexe o texto do bot\u{e3}o Diagn\u{f3}stico.", 14, Color::Dim, Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(tab: Tab) -> Model {
        Model {
            tab,
            version: "1.5.0".into(),
            has_repo: true,
            video: r"C:\v\olhos.mp4".into(),
            video_name: "olhos.mp4".into(),
            paused: Some("janela maximizada".into()),
            volume: 60,
            fit: Some(Fit::Cover),
            recents: (1..=6).map(|i| format!("video de exemplo numero {i}.mp4")).collect(),
            current_recent: Some(0),
            folder_name: "Animados".into(),
            rotate_min: 15,
            pause_covered: true,
            autostart: true,
            check_updates: true,
            new_version: Some("1.6.0".into()),
            ..Model::default()
        }
    }

    #[test]
    fn clickable_areas_stay_inside_and_never_overlap() {
        for tab in [Tab::Control, Tab::Support, Tab::Contact] {
            let hits = build(&sample(tab)).hits;
            for (i, (a, what)) in hits.iter().enumerate() {
                assert!(a.left >= 0 && a.top >= 0 && a.right <= WIDTH && a.bottom <= HEIGHT, "{what:?} fora");
                for (b, other) in &hits[i + 1..] {
                    let apart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
                    assert!(apart, "{what:?} sobrepoe {other:?}");
                }
            }
        }
    }

    /// Gera previas em SVG quando a variavel HUD_SVG aponta para uma pasta.
    #[test]
    fn export_preview() {
        let Ok(dir) = std::env::var("HUD_SVG") else { return };
        for (name, tab) in [("painel", Tab::Control), ("apoiar", Tab::Support), ("contato", Tab::Contact)] {
            let mut out = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" font-family="Bahnschrift, 'DejaVu Sans Condensed', sans-serif">"#);
            let mut model = sample(tab);
            // A imagem da documentacao mostra o uso normal, sem avisos.
            model.new_version = None;
            model.paused = None;
            model.recents = ["olhos.mp4", "chuva.mp4", "galaxia.gif"].map(String::from).to_vec();
            for d in build(&model).draws {
                match d {
                    Draw::Fill(r, c) => out += &format!(r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#{:06x}"/>"##, r.left, r.top, r.right - r.left, r.bottom - r.top, c.rgb()),
                    Draw::Line(a, b, x, y, c) => out += &format!(r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#{:06x}"/>"##, a as f32 + 0.5, b as f32 + 0.5, x as f32 + 0.5, y as f32 + 0.5, c.rgb()),
                    Draw::Text { r, text, size, color, align } => {
                        let (x, anchor) = match align {
                            Align::Left => (r.left, "start"),
                            Align::Center => ((r.left + r.right) / 2, "middle"),
                            Align::Right => (r.right, "end"),
                        };
                        out += &format!(r##"<text x="{x}" y="{}" font-size="{size}" text-anchor="{anchor}" dominant-baseline="central" fill="#{:06x}">{text}</text>"##, (r.top + r.bottom) / 2, color.rgb());
                    }
                    Draw::Preview(r) => out += &format!(r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#000"/><circle cx="170" cy="180" r="34" fill="#eee"/><circle cx="290" cy="180" r="34" fill="#eee"/>"##, r.left, r.top, r.right - r.left, r.bottom - r.top),
                }
            }
            out += "</svg>";
            std::fs::write(format!("{dir}/{name}.svg"), out).unwrap();
        }
    }
}
