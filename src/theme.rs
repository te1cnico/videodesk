//! Cores do painel: tema (escuro, preto, claro) e cor de destaque escolhida pela pessoa.
//! So regras puras, testaveis em qualquer sistema.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    Dark,
    /// Padrao: fundo preto.
    #[default]
    Black,
    Light,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Dark, Mode::Black, Mode::Light];

    /// Nome gravado no arquivo de configuracao.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Dark => "escuro",
            Mode::Black => "preto",
            Mode::Light => "claro",
        }
    }

    pub fn from_key(text: &str) -> Mode {
        Mode::ALL.into_iter().find(|m| m.key() == text.trim()).unwrap_or_default()
    }

    pub fn is_light(self) -> bool {
        self == Mode::Light
    }
}

/// Cor padrao (a ciano de sempre).
pub const DEFAULT_ACCENT: u32 = 0x00E5FF;

/// Cores prontas oferecidas no painel.
pub const PRESETS: [u32; 8] = [
    DEFAULT_ACCENT, // ciano
    0x2BFF88,       // verde
    0x4DA3FF,       // azul
    0xB36BFF,       // roxo
    0xFF4FA3,       // rosa
    0xFF5252,       // vermelho
    0xFF8A3D,       // laranja
    0xFFD84D,       // amarelo
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub mode: Mode,
    /// 0xRRGGBB escolhido pela pessoa (antes do ajuste de contraste).
    pub accent: u32,
}

impl Default for Theme {
    fn default() -> Self {
        Theme { mode: Mode::Black, accent: DEFAULT_ACCENT }
    }
}

fn channels(c: u32) -> [f32; 3] {
    [((c >> 16) & 0xFF) as f32, ((c >> 8) & 0xFF) as f32, (c & 0xFF) as f32]
}

fn pack(c: [f32; 3]) -> u32 {
    let b = |v: f32| v.round().clamp(0.0, 255.0) as u32;
    (b(c[0]) << 16) | (b(c[1]) << 8) | b(c[2])
}

/// Mistura `a` com `b`; `t` = 0 devolve `a`, `t` = 1 devolve `b`.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let (a, b) = (channels(a), channels(b));
    pack([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t))
}

/// Brilho percebido, de 0.0 (preto) a 1.0 (branco).
pub fn luminance(c: u32) -> f32 {
    let [r, g, b] = channels(c);
    (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0
}

/// Garante que a cor de destaque seja legivel sobre o fundo do tema.
fn readable(accent: u32, light: bool) -> u32 {
    let mut c = accent;
    for _ in 0..40 {
        if light && luminance(c) > 0.42 {
            c = mix(c, 0x000000, 0.1);
        } else if !light && luminance(c) < 0.38 {
            c = mix(c, 0xFFFFFF, 0.1);
        } else {
            break;
        }
    }
    c
}

pub fn parse_hex(text: &str) -> Option<u32> {
    let t = text.trim().trim_start_matches('#');
    (t.len() == 6).then(|| u32::from_str_radix(t, 16).ok()).flatten()
}

impl Theme {
    pub fn back(self) -> u32 {
        match self.mode {
            Mode::Dark => 0x060A13,
            Mode::Black => 0x000000,
            Mode::Light => 0xF3F6FA,
        }
    }

    pub fn panel(self) -> u32 {
        match self.mode {
            Mode::Dark => 0x0B1424,
            Mode::Black => 0x0C0C0C,
            Mode::Light => 0xFFFFFF,
        }
    }

    pub fn line(self) -> u32 {
        match self.mode {
            Mode::Dark => 0x17395A,
            Mode::Black => 0x2B2B2B,
            Mode::Light => 0xC3CEDB,
        }
    }

    pub fn text(self) -> u32 {
        match self.mode {
            Mode::Dark => 0xDDF6FF,
            Mode::Black => 0xF2F2F2,
            Mode::Light => 0x111B27,
        }
    }

    pub fn dim(self) -> u32 {
        match self.mode {
            Mode::Dark => 0x6F93AD,
            Mode::Black => 0x8C8C8C,
            Mode::Light => 0x566779,
        }
    }

    pub fn warn(self) -> u32 {
        if self.mode.is_light() { 0xB05E00 } else { 0xFFB547 }
    }

    /// Destaque ja ajustado para ter contraste com o fundo.
    pub fn accent(self) -> u32 {
        readable(self.accent, self.mode.is_light())
    }

    /// Fundo dos botoes e itens ativos: o destaque bem suave sobre o painel.
    pub fn accent_dark(self) -> u32 {
        mix(self.panel(), self.accent(), if self.mode.is_light() { 0.16 } else { 0.28 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_is_black_with_the_classic_cyan() {
        let t = Theme::default();
        assert_eq!((t.mode, t.back(), t.accent()), (Mode::Black, 0x000000, 0x00E5FF));
    }

    #[test]
    fn dark_theme_keeps_the_original_look() {
        let t = Theme { mode: Mode::Dark, accent: DEFAULT_ACCENT };
        assert_eq!(t.accent(), 0x00E5FF);
        assert_eq!((t.back(), t.panel(), t.line()), (0x060A13, 0x0B1424, 0x17395A));
        // Perto do 0x06485C original.
        let d = t.accent_dark();
        assert!((((d >> 8) & 0xFF) as i32 - 0x48).abs() < 12);
    }

    #[test]
    fn dark_accent_is_lightened_on_dark_themes() {
        let t = Theme { mode: Mode::Dark, accent: 0x000080 };
        assert!(luminance(t.accent()) >= 0.3);
    }

    #[test]
    fn bright_accent_is_darkened_on_light_theme() {
        let t = Theme { mode: Mode::Light, accent: 0xFFFF00 };
        assert!(luminance(t.accent()) <= 0.5);
        let bright_text_on_light = luminance(t.text()) < 0.2;
        assert!(bright_text_on_light);
    }

    #[test]
    fn every_preset_is_readable_in_every_mode() {
        for mode in Mode::ALL {
            for accent in PRESETS {
                let t = Theme { mode, accent };
                let gap = (luminance(t.accent()) - luminance(t.back())).abs();
                assert!(gap > 0.25, "{mode:?} {accent:06X} sem contraste ({gap})");
            }
        }
    }

    #[test]
    fn mode_and_hex_round_trip() {
        for m in Mode::ALL {
            assert_eq!(Mode::from_key(m.key()), m);
        }
        assert_eq!(Mode::from_key("lixo"), Mode::Black);
        assert_eq!(parse_hex("#FF8A3D"), Some(0xFF8A3D));
        assert_eq!(parse_hex("ff8a3"), None);
        assert_eq!(parse_hex("zzzzzz"), None);
    }

    #[test]
    fn mix_ends_are_exact() {
        assert_eq!(mix(0x102030, 0xF0E0D0, 0.0), 0x102030);
        assert_eq!(mix(0x102030, 0xF0E0D0, 1.0), 0xF0E0D0);
    }
}
