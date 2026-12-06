use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Style, Visuals};
use serde::{Deserialize, Serialize};

// Drawing & Selection tools
pub const FA_PENCIL: &str = "\u{f303}";
pub const FA_ERASER: &str = "\u{f12d}";
pub const FA_EYEDROPPER: &str = "\u{f1fb}";
pub const FA_FLOOD_FILL: &str = "\u{f576}";
pub const FA_GRADIENT: &str = "\u{f5c3}";
pub const FA_LINE: &str = "\u{f715}";
pub const FA_CURVE: &str = "\u{f55b}";
pub const FA_RECTANGLE: &str = "\u{f0c8}";
pub const FA_ELLIPSE: &str = "\u{f111}";
pub const FA_DITHER: &str = "\u{f43c}";
pub const FA_SHADING: &str = "\u{f042}";
pub const FA_SPRAY: &str = "\u{f5bd}";
pub const FA_SMUDGE: &str = "\u{f043}";
pub const FA_SCATTER: &str = "\u{f005}";
pub const FA_RECT_SELECT: &str = "\u{f5cb}";
pub const FA_LASSO: &str = "\u{f5ee}";
pub const FA_MAGIC_WAND: &str = "\u{f0d0}";
pub const FA_PIVOT: &str = "\u{f05b}";
pub const FA_SWAP: &str = "\u{f0ec}";
pub const FA_SORT: &str = "\u{f0dc}";

// History & Transforms
pub const FA_UNDO: &str = "\u{f2ea}";
pub const FA_REDO: &str = "\u{f2f9}";
pub const FA_FLIP_H: &str = "\u{f337}";
pub const FA_FLIP_V: &str = "\u{f338}";
pub const FA_ROTATE_90: &str = "\u{f2f9}";
pub const FA_OUTLINE: &str = "\u{f84c}";

// Playback & Animation Transport
pub const FA_PLAY: &str = "\u{f04b}";
pub const FA_PAUSE: &str = "\u{f04c}";
pub const FA_STEP_PREV: &str = "\u{f048}";
pub const FA_STEP_NEXT: &str = "\u{f051}";

// Navigation, Zoom & Viewport
pub const FA_ZOOM_IN: &str = "\u{f00e}";
pub const FA_ZOOM_OUT: &str = "\u{f010}";
pub const FA_FIT: &str = "\u{f31e}";
pub const FA_VIEW_FRAME: &str = "\u{f03e}";
pub const FA_VIEW_ATLAS: &str = "\u{f00a}";
pub const FA_GRID_PIXEL: &str = "\u{f84c}";
pub const FA_GRID_TILED: &str = "\u{f009}";

// Common Actions & Operations
pub const FA_PLUS: &str = "\u{f067}";
pub const FA_MINUS: &str = "\u{f068}";
pub const FA_CHECK: &str = "\u{f00c}";
pub const FA_COPY: &str = "\u{f0c5}";
pub const FA_SCISSORS: &str = "\u{f0c4}";
pub const FA_CLIPBOARD: &str = "\u{f0ea}";
pub const FA_TRASH: &str = "\u{f2ed}";
pub const FA_CLOSE: &str = "\u{f00d}";
pub const FA_TAG: &str = "\u{f02b}";
pub const FA_IMPORT: &str = "\u{f56f}";
pub const FA_EXPORT: &str = "\u{f56e}";
pub const FA_PALETTE: &str = "\u{f53f}";
pub const FA_SLIDERS: &str = "\u{f1de}";
pub const FA_BAKE: &str = "\u{f06d}";
pub const FA_FIRE: &str = FA_BAKE;
pub const FA_RESET: &str = "\u{f2ea}";
pub const FA_FOLDER: &str = "\u{f07c}";
pub const FA_SAVE: &str = "\u{f0c7}";
pub const FA_EYE: &str = "\u{f06e}";
pub const FA_EYE_SLASH: &str = "\u{f070}";
pub const FA_LOCK: &str = "\u{f023}";
pub const FA_LOCK_OPEN: &str = "\u{f3c1}";
pub const FA_LAYER_GROUP: &str = "\u{f5fd}";
#[allow(dead_code)]
pub const FA_GLOBE: &str = "\u{f0ac}";
pub const FA_QUESTION: &str = "\u{f059}";
pub const FA_ARROW_UP: &str = "\u{f062}";
pub const FA_ARROW_DOWN: &str = "\u{f063}";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Default)]
pub enum AppTheme {
    #[default]
    StudioDark,
    StudioLight,
    System,
    CrtAmber,
    CrtGreen,
    CrtCyan,
    Famicom,
    MegaDrive,
    Snes,
    GameBoy,
    GameBoyLight,
    SuperGameBoy,
    ZxSpectrum,
    Commodore64,
    MacClassic,
    Pico8,
    CyberpunkNeon,
    Synthwave,
    NordFrost,
    Dracula,
    TokyoNight,
    CatppuccinMocha,
    GruvboxDark,
    MonokaiPro,
    SolarizedDark,
    SolarizedLight,
    Ps1,
    Dreamcast,
    Ps2,
    Windows98,
    AmigaWorkbench,
    AtariSt,
    Msx,
    Apple2,
    DosCga,
}


#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg_panel: Color32,
    pub bg_backdrop: Color32,
    pub bg_widget_inactive: Color32,
    pub bg_widget_hovered: Color32,
    pub bg_widget_active: Color32,
    pub border_subtle: Color32,
    pub border_focused: Color32,
    pub text_primary: Color32,
    pub selection_bg: Color32,
    pub is_light: bool,
}

fn srgb_channel_linear(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(c: Color32) -> f32 {
    0.2126 * srgb_channel_linear(c.r())
        + 0.7152 * srgb_channel_linear(c.g())
        + 0.0722 * srgb_channel_linear(c.b())
}

pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn is_dark_color(c: Color32) -> bool {
    relative_luminance(c) < 0.18
}

pub fn contrast_fg(bg: Color32, preferred_fg: Color32) -> Color32 {
    if contrast_ratio(bg, preferred_fg) >= 4.5 {
        return preferred_fg;
    }
    let dark = Color32::from_rgb(10, 12, 16);
    if contrast_ratio(bg, Color32::WHITE) >= contrast_ratio(bg, dark) {
        Color32::WHITE
    } else {
        dark
    }
}

/// Renders a DaisyUI-style theme preview swatch capsule with 4 signature accent dots.
pub fn draw_theme_swatch_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    bg: Color32,
    dots: [Color32; 4],
) {
    painter.rect_filled(rect, 4.0, bg);
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0, egui::Color32::from_white_alpha(45)),
        egui::StrokeKind::Inside,
    );

    let c = rect.center();
    let dx = rect.width() * 0.22;
    let dy = rect.height() * 0.22;
    let r = (rect.width() * 0.12).clamp(1.8, 2.5);

    painter.circle_filled(egui::pos2(c.x - dx, c.y - dy), r, dots[0]);
    painter.circle_filled(egui::pos2(c.x + dx, c.y - dy), r, dots[1]);
    painter.circle_filled(egui::pos2(c.x - dx, c.y + dy), r, dots[2]);
    painter.circle_filled(egui::pos2(c.x + dx, c.y + dy), r, dots[3]);
}

impl AppTheme {
    pub const ALL: [AppTheme; 35] = [
        AppTheme::StudioDark,
        AppTheme::StudioLight,
        AppTheme::System,
        AppTheme::CrtAmber,
        AppTheme::CrtGreen,
        AppTheme::CrtCyan,
        AppTheme::Famicom,
        AppTheme::MegaDrive,
        AppTheme::Snes,
        AppTheme::GameBoy,
        AppTheme::GameBoyLight,
        AppTheme::SuperGameBoy,
        AppTheme::Ps1,
        AppTheme::Dreamcast,
        AppTheme::Ps2,
        AppTheme::ZxSpectrum,
        AppTheme::Commodore64,
        AppTheme::AmigaWorkbench,
        AppTheme::AtariSt,
        AppTheme::Msx,
        AppTheme::Apple2,
        AppTheme::DosCga,
        AppTheme::MacClassic,
        AppTheme::Windows98,
        AppTheme::Pico8,
        AppTheme::CyberpunkNeon,
        AppTheme::Synthwave,
        AppTheme::NordFrost,
        AppTheme::Dracula,
        AppTheme::TokyoNight,
        AppTheme::CatppuccinMocha,
        AppTheme::GruvboxDark,
        AppTheme::MonokaiPro,
        AppTheme::SolarizedDark,
        AppTheme::SolarizedLight,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::StudioDark => "theme.dark",
            Self::StudioLight => "theme.light",
            Self::System => "theme.system",
            Self::CrtAmber => "theme.amber",
            Self::CrtGreen => "theme.crt_green",
            Self::CrtCyan => "theme.crt_cyan",
            Self::Famicom => "theme.famicom",
            Self::MegaDrive => "theme.megadrive",
            Self::Snes => "theme.snes",
            Self::GameBoy => "theme.gameboy",
            Self::GameBoyLight => "theme.gb_light",
            Self::SuperGameBoy => "theme.super_gb",
            Self::Ps1 => "theme.ps1",
            Self::Dreamcast => "theme.dreamcast",
            Self::Ps2 => "theme.ps2",
            Self::ZxSpectrum => "theme.spectrum",
            Self::Commodore64 => "theme.c64",
            Self::AmigaWorkbench => "theme.amiga",
            Self::AtariSt => "theme.atari_st",
            Self::Msx => "theme.msx",
            Self::Apple2 => "theme.apple2",
            Self::DosCga => "theme.pc_dos",
            Self::MacClassic => "theme.mac_classic",
            Self::Windows98 => "theme.win98",
            Self::Pico8 => "theme.pico8",
            Self::CyberpunkNeon => "theme.cyberpunk",
            Self::Synthwave => "theme.synthwave",
            Self::NordFrost => "theme.nord",
            Self::Dracula => "theme.dracula",
            Self::TokyoNight => "theme.tokyo",
            Self::CatppuccinMocha => "theme.catppuccin",
            Self::GruvboxDark => "theme.gruvbox",
            Self::MonokaiPro => "theme.monokai",
            Self::SolarizedDark => "theme.solarized",
            Self::SolarizedLight => "theme.solarized_light",
        }
    }

    pub fn is_light(self) -> bool {
        self == Self::StudioLight
            || self == Self::SolarizedLight
            || self == Self::MacClassic
            || self == Self::Snes
            || self == Self::Windows98
            || self == Self::Dreamcast
            || self == Self::AtariSt
            || self == Self::Ps1
    }

    pub fn palette(self) -> ThemePalette {
        let is_light = self.is_light();
        let (
            bg_panel,
            bg_backdrop,
            bg_widget_inactive,
            bg_widget_hovered,
            bg_widget_active,
            border_subtle,
            border_focused,
            text_primary,
            selection_bg,
        ) = match self {
            Self::StudioDark | Self::System => (
                Color32::from_rgb(28, 28, 28),
                Color32::from_rgb(18, 18, 18),
                Color32::from_rgb(44, 44, 44),
                Color32::from_rgb(58, 58, 58),
                Color32::from_rgb(76, 76, 76),
                Color32::from_rgb(54, 54, 54),
                Color32::from_rgb(130, 130, 130),
                Color32::from_rgb(220, 220, 220),
                Color32::from_rgb(92, 92, 92),
            ),
            Self::StudioLight => (
                Color32::from_rgb(244, 244, 248),
                Color32::from_rgb(224, 224, 230),
                Color32::from_rgb(232, 232, 240),
                Color32::from_rgb(212, 214, 226),
                Color32::from_rgb(180, 185, 205),
                Color32::from_rgb(175, 178, 195),
                Color32::from_rgb(90, 95, 120),
                Color32::from_rgb(16, 16, 24),
                Color32::from_rgb(60, 100, 210),
            ),
            Self::GameBoy => (
                Color32::from_rgb(36, 78, 36),
                Color32::from_rgb(15, 56, 15),
                Color32::from_rgb(48, 96, 48),
                Color32::from_rgb(60, 112, 60),
                Color32::from_rgb(26, 62, 26),
                Color32::from_rgb(24, 58, 24),
                Color32::from_rgb(196, 224, 96),
                Color32::from_rgb(196, 224, 96),
                Color32::from_rgb(139, 172, 15),
            ),
            Self::CyberpunkNeon => (
                Color32::from_rgb(18, 19, 36),
                Color32::from_rgb(9, 10, 20),
                Color32::from_rgb(30, 32, 58),
                Color32::from_rgb(42, 46, 82),
                Color32::from_rgb(56, 62, 108),
                Color32::from_rgb(255, 0, 85),
                Color32::from_rgb(0, 240, 255),
                Color32::from_rgb(230, 249, 255),
                Color32::from_rgb(205, 0, 72),
            ),
            Self::Synthwave => (
                Color32::from_rgb(36, 23, 52),
                Color32::from_rgb(22, 13, 34),
                Color32::from_rgb(54, 34, 78),
                Color32::from_rgb(74, 46, 106),
                Color32::from_rgb(95, 58, 136),
                Color32::from_rgb(104, 59, 140),
                Color32::from_rgb(255, 210, 117),
                Color32::from_rgb(255, 220, 140),
                Color32::from_rgb(224, 59, 139),
            ),
            Self::NordFrost => (
                Color32::from_rgb(46, 52, 64),
                Color32::from_rgb(36, 41, 51),
                Color32::from_rgb(59, 66, 82),
                Color32::from_rgb(67, 76, 94),
                Color32::from_rgb(76, 86, 106),
                Color32::from_rgb(76, 86, 106),
                Color32::from_rgb(136, 192, 208),
                Color32::from_rgb(236, 239, 244),
                Color32::from_rgb(136, 192, 208),
            ),
            Self::MonokaiPro => (
                Color32::from_rgb(34, 31, 34),
                Color32::from_rgb(25, 24, 26),
                Color32::from_rgb(45, 42, 46),
                Color32::from_rgb(64, 62, 65),
                Color32::from_rgb(82, 80, 84),
                Color32::from_rgb(64, 62, 65),
                Color32::from_rgb(255, 216, 102),
                Color32::from_rgb(252, 252, 250),
                Color32::from_rgb(255, 97, 136),
            ),
            Self::SolarizedDark => (
                Color32::from_rgb(7, 54, 66),
                Color32::from_rgb(0, 43, 54),
                Color32::from_rgb(11, 66, 80),
                Color32::from_rgb(19, 82, 99),
                Color32::from_rgb(20, 82, 98),
                Color32::from_rgb(26, 94, 112),
                Color32::from_rgb(42, 161, 152),
                Color32::from_rgb(178, 194, 194),
                Color32::from_rgb(42, 161, 152),
            ),
            Self::CrtAmber => (
                Color32::from_rgb(28, 18, 0),
                Color32::from_rgb(10, 6, 0),
                Color32::from_rgb(43, 29, 2),
                Color32::from_rgb(61, 42, 4),
                Color32::from_rgb(82, 56, 6),
                Color32::from_rgb(94, 64, 8),
                Color32::from_rgb(255, 176, 0),
                Color32::from_rgb(255, 176, 0),
                Color32::from_rgb(204, 136, 0),
            ),
            Self::CrtGreen => (
                Color32::from_rgb(0, 24, 8),
                Color32::from_rgb(0, 12, 4),
                Color32::from_rgb(0, 42, 16),
                Color32::from_rgb(0, 64, 24),
                Color32::from_rgb(0, 86, 32),
                Color32::from_rgb(0, 56, 20),
                Color32::from_rgb(51, 255, 102),
                Color32::from_rgb(51, 255, 102),
                Color32::from_rgb(0, 128, 48),
            ),
            Self::ZxSpectrum => (
                Color32::from_rgb(18, 18, 24),
                Color32::from_rgb(0, 0, 0),
                Color32::from_rgb(32, 32, 44),
                Color32::from_rgb(36, 48, 128),
                Color32::from_rgb(48, 64, 156),
                Color32::from_rgb(0, 150, 185),
                Color32::from_rgb(255, 48, 48),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(200, 24, 32),
            ),
            Self::Commodore64 => (
                Color32::from_rgb(56, 48, 112),
                Color32::from_rgb(36, 30, 72),
                Color32::from_rgb(72, 64, 136),
                Color32::from_rgb(92, 82, 168),
                Color32::from_rgb(120, 105, 196),
                Color32::from_rgb(40, 32, 84),
                Color32::from_rgb(160, 144, 224),
                Color32::from_rgb(216, 208, 240),
                Color32::from_rgb(160, 144, 224),
            ),
            Self::MacClassic => (
                Color32::from_rgb(222, 222, 222),
                Color32::from_rgb(180, 180, 180),
                Color32::from_rgb(236, 236, 236),
                Color32::from_rgb(208, 208, 208),
                Color32::from_rgb(190, 190, 190),
                Color32::from_rgb(150, 150, 150),
                Color32::from_rgb(30, 30, 30),
                Color32::from_rgb(10, 10, 10),
                Color32::from_rgb(51, 102, 204),
            ),
            Self::Pico8 => (
                Color32::from_rgb(36, 24, 56),
                Color32::from_rgb(20, 12, 32),
                Color32::from_rgb(60, 36, 92),
                Color32::from_rgb(88, 50, 120),
                Color32::from_rgb(110, 64, 150),
                Color32::from_rgb(126, 37, 83),
                Color32::from_rgb(255, 119, 168),
                Color32::from_rgb(255, 241, 232),
                Color32::from_rgb(255, 119, 168),
            ),
            Self::Dracula => (
                Color32::from_rgb(40, 42, 54),
                Color32::from_rgb(33, 34, 44),
                Color32::from_rgb(52, 55, 70),
                Color32::from_rgb(68, 71, 90),
                Color32::from_rgb(88, 92, 116),
                Color32::from_rgb(68, 71, 90),
                Color32::from_rgb(139, 233, 253),
                Color32::from_rgb(248, 248, 242),
                Color32::from_rgb(189, 147, 249),
            ),
            Self::TokyoNight => (
                Color32::from_rgb(26, 27, 38),
                Color32::from_rgb(19, 20, 29),
                Color32::from_rgb(36, 40, 59),
                Color32::from_rgb(53, 59, 87),
                Color32::from_rgb(68, 76, 112),
                Color32::from_rgb(41, 46, 66),
                Color32::from_rgb(187, 154, 247),
                Color32::from_rgb(192, 202, 245),
                Color32::from_rgb(122, 162, 247),
            ),
            Self::CatppuccinMocha => (
                Color32::from_rgb(30, 30, 46),
                Color32::from_rgb(24, 24, 37),
                Color32::from_rgb(49, 50, 68),
                Color32::from_rgb(69, 71, 90),
                Color32::from_rgb(88, 91, 114),
                Color32::from_rgb(69, 71, 90),
                Color32::from_rgb(245, 194, 231),
                Color32::from_rgb(205, 214, 244),
                Color32::from_rgb(180, 190, 254),
            ),
            Self::GruvboxDark => (
                Color32::from_rgb(40, 40, 40),
                Color32::from_rgb(29, 32, 33),
                Color32::from_rgb(60, 56, 54),
                Color32::from_rgb(80, 73, 69),
                Color32::from_rgb(102, 92, 84),
                Color32::from_rgb(80, 73, 69),
                Color32::from_rgb(254, 128, 25),
                Color32::from_rgb(235, 219, 178),
                Color32::from_rgb(214, 93, 14),
            ),
            Self::SolarizedLight => (
                Color32::from_rgb(253, 246, 227),
                Color32::from_rgb(238, 232, 213),
                Color32::from_rgb(238, 232, 213),
                Color32::from_rgb(218, 210, 185),
                Color32::from_rgb(200, 192, 168),
                Color32::from_rgb(195, 186, 158),
                Color32::from_rgb(38, 139, 210),
                Color32::from_rgb(7, 54, 66),
                Color32::from_rgb(42, 161, 152),
            ),
            Self::CrtCyan => (
                Color32::from_rgb(0, 20, 28),
                Color32::from_rgb(0, 10, 16),
                Color32::from_rgb(0, 36, 50),
                Color32::from_rgb(0, 56, 76),
                Color32::from_rgb(0, 76, 102),
                Color32::from_rgb(0, 50, 68),
                Color32::from_rgb(0, 229, 255),
                Color32::from_rgb(51, 235, 255),
                Color32::from_rgb(0, 120, 150),
            ),
            Self::Famicom => (
                Color32::from_rgb(120, 24, 36),
                Color32::from_rgb(72, 12, 22),
                Color32::from_rgb(148, 36, 50),
                Color32::from_rgb(180, 48, 64),
                Color32::from_rgb(205, 56, 74),
                Color32::from_rgb(88, 16, 26),
                Color32::from_rgb(235, 195, 80),
                Color32::from_rgb(248, 242, 224),
                Color32::from_rgb(215, 170, 50),
            ),
            Self::MegaDrive => (
                Color32::from_rgb(24, 25, 28),
                Color32::from_rgb(14, 15, 18),
                Color32::from_rgb(38, 40, 46),
                Color32::from_rgb(54, 58, 68),
                Color32::from_rgb(70, 75, 88),
                Color32::from_rgb(48, 52, 62),
                Color32::from_rgb(0, 136, 255),
                Color32::from_rgb(235, 238, 245),
                Color32::from_rgb(0, 110, 220),
            ),
            Self::Snes => (
                Color32::from_rgb(208, 208, 218),
                Color32::from_rgb(180, 180, 194),
                Color32::from_rgb(222, 222, 230),
                Color32::from_rgb(192, 192, 206),
                Color32::from_rgb(175, 175, 190),
                Color32::from_rgb(160, 160, 178),
                Color32::from_rgb(141, 121, 178),
                Color32::from_rgb(28, 26, 36),
                Color32::from_rgb(108, 90, 168),
            ),
            Self::GameBoyLight => (
                Color32::from_rgb(22, 92, 78),
                Color32::from_rgb(10, 52, 44),
                Color32::from_rgb(24, 96, 82),
                Color32::from_rgb(28, 108, 92),
                Color32::from_rgb(34, 122, 104),
                Color32::from_rgb(16, 74, 62),
                Color32::from_rgb(72, 255, 216),
                Color32::from_rgb(195, 255, 240),
                Color32::from_rgb(45, 185, 156),
            ),
            Self::SuperGameBoy => (
                Color32::from_rgb(52, 44, 76),
                Color32::from_rgb(34, 28, 52),
                Color32::from_rgb(70, 60, 100),
                Color32::from_rgb(92, 78, 128),
                Color32::from_rgb(115, 98, 158),
                Color32::from_rgb(40, 32, 60),
                Color32::from_rgb(255, 110, 140),
                Color32::from_rgb(240, 235, 250),
                Color32::from_rgb(230, 80, 120),
            ),
            Self::Ps1 => (
                Color32::from_rgb(216, 216, 222),
                Color32::from_rgb(194, 194, 202),
                Color32::from_rgb(228, 228, 234),
                Color32::from_rgb(238, 238, 244),
                Color32::from_rgb(182, 182, 194),
                Color32::from_rgb(164, 164, 176),
                Color32::from_rgb(65, 125, 245),
                Color32::from_rgb(26, 26, 32),
                Color32::from_rgb(65, 125, 245),
            ),
            Self::Dreamcast => (
                Color32::from_rgb(238, 238, 242),
                Color32::from_rgb(218, 220, 226),
                Color32::from_rgb(226, 227, 233),
                Color32::from_rgb(210, 212, 222),
                Color32::from_rgb(195, 197, 208),
                Color32::from_rgb(186, 188, 198),
                Color32::from_rgb(255, 92, 0),
                Color32::from_rgb(24, 26, 34),
                Color32::from_rgb(255, 106, 16),
            ),
            Self::Ps2 => (
                Color32::from_rgb(18, 20, 30),
                Color32::from_rgb(10, 11, 18),
                Color32::from_rgb(30, 34, 52),
                Color32::from_rgb(44, 50, 78),
                Color32::from_rgb(58, 66, 104),
                Color32::from_rgb(38, 44, 68),
                Color32::from_rgb(0, 210, 255),
                Color32::from_rgb(225, 235, 255),
                Color32::from_rgb(20, 60, 180),
            ),
            Self::Windows98 => (
                Color32::from_rgb(192, 192, 192),
                Color32::from_rgb(0, 128, 128),
                Color32::from_rgb(208, 208, 208),
                Color32::from_rgb(224, 224, 224),
                Color32::from_rgb(168, 168, 168),
                Color32::from_rgb(118, 118, 118),
                Color32::from_rgb(0, 0, 128),
                Color32::from_rgb(0, 0, 0),
                Color32::from_rgb(0, 0, 128),
            ),
            Self::AmigaWorkbench => (
                Color32::from_rgb(0, 74, 152),
                Color32::from_rgb(0, 44, 96),
                Color32::from_rgb(12, 88, 174),
                Color32::from_rgb(22, 102, 192),
                Color32::from_rgb(28, 110, 204),
                Color32::from_rgb(0, 62, 132),
                Color32::from_rgb(255, 136, 0),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(255, 136, 0),
            ),
            Self::AtariSt => (
                Color32::from_rgb(218, 220, 214),
                Color32::from_rgb(190, 194, 184),
                Color32::from_rgb(230, 232, 226),
                Color32::from_rgb(205, 208, 200),
                Color32::from_rgb(185, 188, 180),
                Color32::from_rgb(152, 156, 144),
                Color32::from_rgb(24, 98, 136),
                Color32::from_rgb(20, 22, 18),
                Color32::from_rgb(34, 116, 158),
            ),
            Self::Msx => (
                Color32::from_rgb(24, 28, 64),
                Color32::from_rgb(12, 14, 38),
                Color32::from_rgb(38, 44, 92),
                Color32::from_rgb(52, 60, 120),
                Color32::from_rgb(68, 78, 150),
                Color32::from_rgb(48, 54, 108),
                Color32::from_rgb(240, 80, 140),
                Color32::from_rgb(238, 242, 255),
                Color32::from_rgb(48, 180, 220),
            ),
            Self::Apple2 => (
                Color32::from_rgb(16, 22, 16),
                Color32::from_rgb(8, 12, 8),
                Color32::from_rgb(26, 36, 26),
                Color32::from_rgb(38, 54, 38),
                Color32::from_rgb(50, 72, 50),
                Color32::from_rgb(32, 48, 32),
                Color32::from_rgb(154, 76, 222),
                Color32::from_rgb(52, 230, 88),
                Color32::from_rgb(20, 122, 44),
            ),
            Self::DosCga => (
                Color32::from_rgb(8, 26, 92),
                Color32::from_rgb(4, 14, 52),
                Color32::from_rgb(12, 38, 120),
                Color32::from_rgb(16, 56, 148),
                Color32::from_rgb(0, 96, 112),
                Color32::from_rgb(0, 128, 140),
                Color32::from_rgb(255, 255, 85),
                Color32::from_rgb(240, 248, 255),
                Color32::from_rgb(0, 152, 152),
            ),
        };

        ThemePalette {
            bg_panel,
            bg_backdrop,
            bg_widget_inactive,
            bg_widget_hovered,
            bg_widget_active,
            border_subtle,
            border_focused,
            text_primary,
            selection_bg,
            is_light,
        }
    }

    /// Returns the background color and 4 signature accent dots for the theme preview swatch.
    pub fn swatch_colors(self) -> (Color32, [Color32; 4]) {
        match self {
            Self::StudioDark => (
                Color32::from_rgb(28, 28, 28),
                [
                    Color32::from_rgb(92, 92, 92),
                    Color32::from_rgb(130, 130, 130),
                    Color32::from_rgb(180, 180, 180),
                    Color32::from_rgb(240, 240, 240),
                ],
            ),
            Self::StudioLight => (
                Color32::from_rgb(244, 244, 248),
                [
                    Color32::from_rgb(60, 100, 210),
                    Color32::from_rgb(90, 95, 120),
                    Color32::from_rgb(175, 178, 195),
                    Color32::from_rgb(20, 20, 28),
                ],
            ),
            Self::System => (
                Color32::from_rgb(34, 34, 38),
                [
                    Color32::from_rgb(58, 130, 247),
                    Color32::from_rgb(96, 165, 250),
                    Color32::from_rgb(156, 163, 175),
                    Color32::from_rgb(243, 244, 246),
                ],
            ),
            Self::CrtAmber => (
                Color32::from_rgb(26, 15, 0),
                [
                    Color32::from_rgb(255, 176, 0),
                    Color32::from_rgb(255, 128, 0),
                    Color32::from_rgb(255, 208, 64),
                    Color32::from_rgb(255, 250, 224),
                ],
            ),
            Self::CrtGreen => (
                Color32::from_rgb(0, 21, 5),
                [
                    Color32::from_rgb(0, 255, 102),
                    Color32::from_rgb(0, 204, 68),
                    Color32::from_rgb(51, 255, 136),
                    Color32::from_rgb(208, 255, 216),
                ],
            ),
            Self::CrtCyan => (
                Color32::from_rgb(0, 18, 26),
                [
                    Color32::from_rgb(0, 229, 255),
                    Color32::from_rgb(0, 153, 204),
                    Color32::from_rgb(102, 240, 255),
                    Color32::from_rgb(224, 250, 255),
                ],
            ),
            Self::Famicom => (
                Color32::from_rgb(120, 24, 36),
                [
                    Color32::from_rgb(215, 170, 50),
                    Color32::from_rgb(235, 195, 80),
                    Color32::from_rgb(205, 56, 74),
                    Color32::from_rgb(248, 242, 224),
                ],
            ),
            Self::MegaDrive => (
                Color32::from_rgb(24, 25, 28),
                [
                    Color32::from_rgb(0, 136, 255),
                    Color32::from_rgb(255, 59, 48),
                    Color32::from_rgb(235, 238, 245),
                    Color32::from_rgb(120, 125, 138),
                ],
            ),
            Self::Snes => (
                Color32::from_rgb(208, 208, 218),
                [
                    Color32::from_rgb(123, 82, 171),
                    Color32::from_rgb(79, 159, 235),
                    Color32::from_rgb(245, 212, 66),
                    Color32::from_rgb(76, 217, 100),
                ],
            ),
            Self::GameBoy => (
                Color32::from_rgb(48, 98, 48),
                [
                    Color32::from_rgb(15, 56, 15),
                    Color32::from_rgb(48, 98, 48),
                    Color32::from_rgb(139, 172, 15),
                    Color32::from_rgb(155, 188, 15),
                ],
            ),
            Self::GameBoyLight => (
                Color32::from_rgb(16, 53, 48),
                [
                    Color32::from_rgb(0, 229, 176),
                    Color32::from_rgb(0, 153, 128),
                    Color32::from_rgb(51, 255, 208),
                    Color32::from_rgb(208, 255, 245),
                ],
            ),
            Self::SuperGameBoy => (
                Color32::from_rgb(34, 38, 56),
                [
                    Color32::from_rgb(72, 104, 200),
                    Color32::from_rgb(200, 72, 88),
                    Color32::from_rgb(72, 200, 128),
                    Color32::from_rgb(232, 232, 248),
                ],
            ),
            Self::Ps1 => (
                Color32::from_rgb(216, 216, 222),
                [
                    Color32::from_rgb(0, 200, 130),
                    Color32::from_rgb(240, 60, 70),
                    Color32::from_rgb(65, 125, 245),
                    Color32::from_rgb(235, 90, 165),
                ],
            ),
            Self::Dreamcast => (
                Color32::from_rgb(238, 238, 242),
                [
                    Color32::from_rgb(255, 102, 0),
                    Color32::from_rgb(0, 136, 255),
                    Color32::from_rgb(255, 204, 0),
                    Color32::from_rgb(0, 204, 102),
                ],
            ),
            Self::Ps2 => (
                Color32::from_rgb(13, 17, 26),
                [
                    Color32::from_rgb(0, 85, 255),
                    Color32::from_rgb(0, 210, 255),
                    Color32::from_rgb(127, 156, 245),
                    Color32::from_rgb(224, 231, 255),
                ],
            ),
            Self::ZxSpectrum => (
                Color32::from_rgb(16, 16, 24),
                [
                    Color32::from_rgb(215, 0, 0),
                    Color32::from_rgb(0, 215, 0),
                    Color32::from_rgb(215, 215, 0),
                    Color32::from_rgb(0, 0, 215),
                ],
            ),
            Self::Commodore64 => (
                Color32::from_rgb(56, 56, 144),
                [
                    Color32::from_rgb(104, 104, 216),
                    Color32::from_rgb(160, 160, 255),
                    Color32::from_rgb(136, 112, 48),
                    Color32::from_rgb(255, 255, 255),
                ],
            ),
            Self::AmigaWorkbench => (
                Color32::from_rgb(0, 85, 170),
                [
                    Color32::from_rgb(255, 136, 0),
                    Color32::from_rgb(255, 255, 255),
                    Color32::from_rgb(0, 0, 0),
                    Color32::from_rgb(85, 170, 255),
                ],
            ),
            Self::AtariSt => (
                Color32::from_rgb(220, 220, 220),
                [
                    Color32::from_rgb(0, 0, 0),
                    Color32::from_rgb(0, 170, 0),
                    Color32::from_rgb(170, 0, 0),
                    Color32::from_rgb(85, 85, 85),
                ],
            ),
            Self::Msx => (
                Color32::from_rgb(16, 20, 40),
                [
                    Color32::from_rgb(64, 192, 64),
                    Color32::from_rgb(80, 80, 240),
                    Color32::from_rgb(224, 64, 64),
                    Color32::from_rgb(240, 240, 240),
                ],
            ),
            Self::Apple2 => (
                Color32::from_rgb(10, 20, 10),
                [
                    Color32::from_rgb(51, 255, 51),
                    Color32::from_rgb(0, 170, 0),
                    Color32::from_rgb(102, 255, 102),
                    Color32::from_rgb(204, 255, 204),
                ],
            ),
            Self::DosCga => (
                Color32::from_rgb(0, 0, 170),
                [
                    Color32::from_rgb(0, 170, 170),
                    Color32::from_rgb(170, 0, 170),
                    Color32::from_rgb(170, 170, 170),
                    Color32::from_rgb(255, 255, 255),
                ],
            ),
            Self::MacClassic => (
                Color32::from_rgb(255, 255, 255),
                [
                    Color32::from_rgb(0, 0, 0),
                    Color32::from_rgb(85, 85, 85),
                    Color32::from_rgb(170, 170, 170),
                    Color32::from_rgb(220, 220, 220),
                ],
            ),
            Self::Windows98 => (
                Color32::from_rgb(198, 198, 198),
                [
                    Color32::from_rgb(0, 0, 128),
                    Color32::from_rgb(0, 128, 128),
                    Color32::from_rgb(255, 255, 255),
                    Color32::from_rgb(128, 128, 128),
                ],
            ),
            Self::Pico8 => (
                Color32::from_rgb(29, 43, 83),
                [
                    Color32::from_rgb(255, 0, 77),
                    Color32::from_rgb(255, 163, 0),
                    Color32::from_rgb(255, 236, 39),
                    Color32::from_rgb(0, 228, 54),
                ],
            ),
            Self::CyberpunkNeon => (
                Color32::from_rgb(18, 19, 36),
                [
                    Color32::from_rgb(255, 0, 85),
                    Color32::from_rgb(0, 240, 255),
                    Color32::from_rgb(255, 230, 0),
                    Color32::from_rgb(230, 249, 255),
                ],
            ),
            Self::Synthwave => (
                Color32::from_rgb(36, 23, 52),
                [
                    Color32::from_rgb(255, 42, 133),
                    Color32::from_rgb(138, 43, 226),
                    Color32::from_rgb(0, 240, 255),
                    Color32::from_rgb(248, 231, 28),
                ],
            ),
            Self::NordFrost => (
                Color32::from_rgb(46, 52, 64),
                [
                    Color32::from_rgb(136, 192, 208),
                    Color32::from_rgb(129, 161, 193),
                    Color32::from_rgb(94, 129, 172),
                    Color32::from_rgb(236, 239, 244),
                ],
            ),
            Self::Dracula => (
                Color32::from_rgb(40, 42, 54),
                [
                    Color32::from_rgb(189, 147, 249),
                    Color32::from_rgb(255, 121, 198),
                    Color32::from_rgb(139, 233, 253),
                    Color32::from_rgb(80, 250, 123),
                ],
            ),
            Self::TokyoNight => (
                Color32::from_rgb(26, 27, 38),
                [
                    Color32::from_rgb(122, 162, 247),
                    Color32::from_rgb(187, 154, 247),
                    Color32::from_rgb(125, 207, 255),
                    Color32::from_rgb(192, 202, 245),
                ],
            ),
            Self::CatppuccinMocha => (
                Color32::from_rgb(30, 30, 46),
                [
                    Color32::from_rgb(203, 166, 247),
                    Color32::from_rgb(243, 139, 168),
                    Color32::from_rgb(137, 180, 250),
                    Color32::from_rgb(166, 227, 161),
                ],
            ),
            Self::GruvboxDark => (
                Color32::from_rgb(40, 40, 40),
                [
                    Color32::from_rgb(251, 73, 52),
                    Color32::from_rgb(184, 187, 38),
                    Color32::from_rgb(250, 189, 47),
                    Color32::from_rgb(131, 165, 152),
                ],
            ),
            Self::MonokaiPro => (
                Color32::from_rgb(34, 31, 34),
                [
                    Color32::from_rgb(255, 97, 136),
                    Color32::from_rgb(169, 220, 118),
                    Color32::from_rgb(255, 216, 102),
                    Color32::from_rgb(120, 220, 232),
                ],
            ),
            Self::SolarizedDark => (
                Color32::from_rgb(7, 54, 66),
                [
                    Color32::from_rgb(38, 139, 210),
                    Color32::from_rgb(42, 161, 152),
                    Color32::from_rgb(181, 137, 0),
                    Color32::from_rgb(203, 75, 22),
                ],
            ),
            Self::SolarizedLight => (
                Color32::from_rgb(253, 246, 227),
                [
                    Color32::from_rgb(38, 139, 210),
                    Color32::from_rgb(42, 161, 152),
                    Color32::from_rgb(181, 137, 0),
                    Color32::from_rgb(203, 75, 22),
                ],
            ),
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let mut style: Style = (*ctx.global_style()).clone();

        if self == Self::System {
            let mut visuals = match ctx.system_theme() {
                Some(egui::Theme::Light) => Visuals::light(),
                _ => Visuals::dark(),
            };
            visuals.window_corner_radius = CornerRadius::same(4);
            style.spacing.item_spacing = egui::vec2(5.0, 4.0);
            style.spacing.button_padding = egui::vec2(6.0, 3.0);
            style.spacing.window_margin = egui::Margin::same(8);
            style.visuals = visuals;
            ctx.set_global_style(style);
            return;
        }

        let p = self.palette();
        let mut visuals = if p.is_light {
            Visuals::light()
        } else {
            Visuals::dark()
        };

        visuals.panel_fill = p.bg_panel;
        visuals.window_fill = p.bg_panel;
        visuals.extreme_bg_color = p.bg_backdrop;
        visuals.faint_bg_color = p.bg_widget_inactive;
        visuals.code_bg_color = p.bg_widget_inactive;
        visuals.override_text_color = None;

        let strong_fg = if p.is_light {
            if is_dark_color(p.text_primary) {
                p.text_primary
            } else {
                Color32::from_rgb(15, 15, 18)
            }
        } else {
            if !is_dark_color(p.text_primary) {
                p.text_primary
            } else {
                Color32::from_rgb(240, 240, 245)
            }
        };

        let noninteractive_fg = contrast_fg(p.bg_panel, p.text_primary);
        let inactive_fg = contrast_fg(p.bg_widget_inactive, p.text_primary);
        let hovered_fg = contrast_fg(p.bg_widget_hovered, p.text_primary);
        let open_fg = contrast_fg(p.bg_widget_hovered, p.text_primary);

        visuals.widgets.noninteractive.bg_fill = p.bg_panel;
        visuals.widgets.noninteractive.weak_bg_fill = p.bg_panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_subtle);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, noninteractive_fg);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(2);

        visuals.widgets.inactive.bg_fill = p.bg_widget_inactive;
        visuals.widgets.inactive.weak_bg_fill = p.bg_widget_inactive;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border_subtle);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, inactive_fg);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(3);

        visuals.widgets.hovered.bg_fill = p.bg_widget_hovered;
        visuals.widgets.hovered.weak_bg_fill = p.bg_widget_hovered;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_focused);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, hovered_fg);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(3);

        visuals.widgets.active.bg_fill = p.bg_widget_active;
        visuals.widgets.active.weak_bg_fill = p.bg_widget_active;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.border_focused);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, contrast_fg(p.bg_widget_active, strong_fg));
        visuals.widgets.active.corner_radius = CornerRadius::same(3);

        visuals.widgets.open.bg_fill = p.bg_widget_hovered;
        visuals.widgets.open.weak_bg_fill = p.bg_widget_hovered;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.border_focused);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0, open_fg);
        visuals.widgets.open.corner_radius = CornerRadius::same(3);

        visuals.selection.bg_fill = p.selection_bg;
        visuals.selection.stroke = Stroke::new(1.0, contrast_fg(p.selection_bg, Color32::WHITE));

        if p.is_light {
            visuals.warn_fg_color = Color32::from_rgb(122, 56, 0);
            visuals.error_fg_color = Color32::from_rgb(160, 12, 12);
            visuals.hyperlink_color = Color32::from_rgb(12, 68, 175);
        } else {
            visuals.warn_fg_color = Color32::from_rgb(255, 204, 72);
            visuals.error_fg_color = Color32::from_rgb(255, 185, 185);
            visuals.hyperlink_color = Color32::from_rgb(150, 210, 255);
        }

        visuals.window_corner_radius = CornerRadius::same(4);
        visuals.window_stroke = Stroke::new(1.0, p.border_subtle);

        style.spacing.item_spacing = egui::vec2(5.0, 4.0);
        style.spacing.button_padding = egui::vec2(6.0, 3.0);
        style.spacing.window_margin = egui::Margin::same(8);
        style.visuals = visuals;

        ctx.set_global_style(style);
    }

    pub fn timeline_colors_for_visuals(self, is_dark_ui: bool) -> TimelineColors {
        if self == Self::System {
            if is_dark_ui {
                Self::StudioDark.timeline_colors()
            } else {
                Self::StudioLight.timeline_colors()
            }
        } else {
            self.timeline_colors()
        }
    }

    pub fn timeline_colors(self) -> TimelineColors {
        match self {
            Self::CrtAmber => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(28, 18, 0),
                ruler_hdr_stroke: Color32::from_rgb(94, 64, 8),
                ruler_cell_bg: Color32::from_rgb(18, 12, 0),
                ruler_cell_active_bg: Color32::from_rgb(60, 40, 4),
                ruler_playhead_bg: Color32::from_rgb(94, 64, 8),
                ruler_tick_stroke: Color32::from_rgb(94, 64, 8),
                ruler_text: Color32::from_rgb(204, 136, 0),
                ruler_text_active: Color32::from_rgb(255, 176, 0),

                track_hdr_bg: Color32::from_rgb(22, 14, 0),
                track_hdr_active_bg: Color32::from_rgb(44, 28, 2),
                track_border: Color32::from_rgb(94, 64, 8),
                track_border_active: Color32::from_rgb(255, 176, 0),
                track_active_stripe: Color32::from_rgb(255, 176, 0),

                clip_bg: Color32::from_rgb(14, 8, 0),
                clip_bg_hidden: Color32::from_rgb(10, 6, 0),
                clip_active_frame_bg: Color32::from_rgb(32, 20, 2),
                clip_active_cell_bg: Color32::from_rgb(52, 34, 4),
                clip_hdr_bg: Color32::from_rgb(38, 24, 2),
                clip_hdr_active_layer_bg: Color32::from_rgb(76, 50, 6),
                clip_hdr_active_cell_bg: Color32::from_rgb(255, 176, 0),
                clip_hdr_text: Color32::from_rgb(204, 136, 0),
                clip_hdr_active_text: Color32::from_rgb(10, 6, 0),

                thumb_bg: Color32::from_rgb(10, 6, 0),
                thumb_border: Some(Color32::from_rgb(60, 40, 4)),
                clip_border: Color32::from_rgb(60, 40, 4),
                clip_border_active_frame: Color32::from_rgb(204, 136, 0),
                clip_border_active_cell: Color32::from_rgb(255, 176, 0),
            },
            Self::CrtGreen => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(0, 24, 8),
                ruler_hdr_stroke: Color32::from_rgb(0, 56, 20),
                ruler_cell_bg: Color32::from_rgb(0, 16, 6),
                ruler_cell_active_bg: Color32::from_rgb(0, 48, 16),
                ruler_playhead_bg: Color32::from_rgb(0, 64, 22),
                ruler_tick_stroke: Color32::from_rgb(0, 56, 20),
                ruler_text: Color32::from_rgb(0, 200, 50),
                ruler_text_active: Color32::from_rgb(0, 255, 65),

                track_hdr_bg: Color32::from_rgb(0, 20, 7),
                track_hdr_active_bg: Color32::from_rgb(0, 36, 12),
                track_border: Color32::from_rgb(0, 56, 20),
                track_border_active: Color32::from_rgb(0, 255, 65),
                track_active_stripe: Color32::from_rgb(0, 255, 65),

                clip_bg: Color32::from_rgb(0, 12, 4),
                clip_bg_hidden: Color32::from_rgb(0, 8, 3),
                clip_active_frame_bg: Color32::from_rgb(0, 28, 10),
                clip_active_cell_bg: Color32::from_rgb(0, 44, 15),
                clip_hdr_bg: Color32::from_rgb(0, 32, 11),
                clip_hdr_active_layer_bg: Color32::from_rgb(0, 60, 22),
                clip_hdr_active_cell_bg: Color32::from_rgb(0, 255, 65),
                clip_hdr_text: Color32::from_rgb(0, 200, 50),
                clip_hdr_active_text: Color32::from_rgb(0, 12, 4),

                thumb_bg: Color32::from_rgb(0, 12, 4),
                thumb_border: Some(Color32::from_rgb(0, 48, 16)),
                clip_border: Color32::from_rgb(0, 48, 16),
                clip_border_active_frame: Color32::from_rgb(51, 255, 102),
                clip_border_active_cell: Color32::from_rgb(0, 255, 65),
            },
            Self::CrtCyan => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(0, 24, 28),
                ruler_hdr_stroke: Color32::from_rgb(0, 60, 70),
                ruler_cell_bg: Color32::from_rgb(0, 16, 20),
                ruler_cell_active_bg: Color32::from_rgb(0, 48, 56),
                ruler_playhead_bg: Color32::from_rgb(0, 64, 76),
                ruler_tick_stroke: Color32::from_rgb(0, 56, 68),
                ruler_text: Color32::from_rgb(0, 200, 230),
                ruler_text_active: Color32::from_rgb(0, 255, 255),

                track_hdr_bg: Color32::from_rgb(0, 20, 24),
                track_hdr_active_bg: Color32::from_rgb(0, 38, 46),
                track_border: Color32::from_rgb(0, 56, 68),
                track_border_active: Color32::from_rgb(0, 255, 255),
                track_active_stripe: Color32::from_rgb(0, 255, 255),

                clip_bg: Color32::from_rgb(0, 12, 16),
                clip_bg_hidden: Color32::from_rgb(0, 8, 12),
                clip_active_frame_bg: Color32::from_rgb(0, 28, 36),
                clip_active_cell_bg: Color32::from_rgb(0, 48, 60),
                clip_hdr_bg: Color32::from_rgb(0, 32, 40),
                clip_hdr_active_layer_bg: Color32::from_rgb(0, 65, 80),
                clip_hdr_active_cell_bg: Color32::from_rgb(0, 255, 255),
                clip_hdr_text: Color32::from_rgb(0, 200, 230),
                clip_hdr_active_text: Color32::from_rgb(0, 12, 16),

                thumb_bg: Color32::from_rgb(0, 10, 14),
                thumb_border: Some(Color32::from_rgb(0, 48, 60)),
                clip_border: Color32::from_rgb(0, 48, 60),
                clip_border_active_frame: Color32::from_rgb(0, 200, 230),
                clip_border_active_cell: Color32::from_rgb(0, 255, 255),
            },
            Self::Windows98 => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(198, 198, 198),
                ruler_hdr_stroke: Color32::from_rgb(128, 128, 128),
                ruler_cell_bg: Color32::from_rgb(212, 212, 212),
                ruler_cell_active_bg: Color32::from_rgb(0, 0, 128),
                ruler_playhead_bg: Color32::from_rgb(0, 0, 128),
                ruler_tick_stroke: Color32::from_rgb(128, 128, 128),
                ruler_text: Color32::from_rgb(0, 0, 0),
                ruler_text_active: Color32::WHITE,

                track_hdr_bg: Color32::from_rgb(198, 198, 198),
                track_hdr_active_bg: Color32::from_rgb(218, 218, 218),
                track_border: Color32::from_rgb(128, 128, 128),
                track_border_active: Color32::from_rgb(0, 0, 128),
                track_active_stripe: Color32::from_rgb(0, 0, 128),

                clip_bg: Color32::from_rgb(212, 212, 212),
                clip_bg_hidden: Color32::from_rgb(190, 190, 190),
                clip_active_frame_bg: Color32::from_rgb(226, 226, 226),
                clip_active_cell_bg: Color32::from_rgb(240, 240, 240),
                clip_hdr_bg: Color32::from_rgb(180, 180, 180),
                clip_hdr_active_layer_bg: Color32::from_rgb(0, 0, 128),
                clip_hdr_active_cell_bg: Color32::from_rgb(0, 0, 128),
                clip_hdr_text: Color32::from_rgb(0, 0, 0),
                clip_hdr_active_text: Color32::WHITE,

                thumb_bg: Color32::WHITE,
                thumb_border: Some(Color32::from_rgb(128, 128, 128)),
                clip_border: Color32::from_rgb(128, 128, 128),
                clip_border_active_frame: Color32::from_rgb(0, 0, 128),
                clip_border_active_cell: Color32::from_rgb(0, 0, 128),
            },
            Self::CyberpunkNeon => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(18, 19, 36),
                ruler_hdr_stroke: Color32::from_rgb(255, 0, 85),
                ruler_cell_bg: Color32::from_rgb(18, 19, 36),
                ruler_cell_active_bg: Color32::from_rgb(30, 32, 58),
                ruler_playhead_bg: Color32::from_rgb(255, 0, 85),
                ruler_tick_stroke: Color32::from_rgb(60, 40, 80),
                ruler_text: Color32::from_rgb(200, 220, 240),
                ruler_text_active: Color32::from_rgb(0, 240, 255),

                track_hdr_bg: Color32::from_rgb(18, 19, 36),
                track_hdr_active_bg: Color32::from_rgb(30, 32, 58),
                track_border: Color32::from_rgb(255, 0, 85),
                track_border_active: Color32::from_rgb(0, 240, 255),
                track_active_stripe: Color32::from_rgb(0, 240, 255),

                clip_bg: Color32::from_rgb(18, 19, 36),
                clip_bg_hidden: Color32::from_rgb(9, 10, 20),
                clip_active_frame_bg: Color32::from_rgb(26, 28, 52),
                clip_active_cell_bg: Color32::from_rgb(34, 38, 70),
                clip_hdr_bg: Color32::from_rgb(30, 32, 58),
                clip_hdr_active_layer_bg: Color32::from_rgb(42, 46, 82),
                clip_hdr_active_cell_bg: Color32::from_rgb(0, 240, 255),
                clip_hdr_text: Color32::from_rgb(200, 220, 240),
                clip_hdr_active_text: Color32::from_rgb(9, 10, 20),

                thumb_bg: Color32::from_rgb(9, 10, 20),
                thumb_border: Some(Color32::from_rgb(42, 46, 82)),
                clip_border: Color32::from_rgb(255, 0, 85),
                clip_border_active_frame: Color32::from_rgb(0, 240, 255),
                clip_border_active_cell: Color32::from_rgb(0, 240, 255),
            },
            Self::StudioLight => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(238, 240, 246),
                ruler_hdr_stroke: Color32::from_rgb(195, 202, 215),
                ruler_cell_bg: Color32::from_rgb(232, 236, 244),
                ruler_cell_active_bg: Color32::from_rgb(212, 224, 244),
                ruler_playhead_bg: Color32::from_rgb(60, 100, 210),
                ruler_tick_stroke: Color32::from_rgb(205, 210, 220),
                ruler_text: Color32::from_rgb(60, 65, 80),
                ruler_text_active: Color32::from_rgb(10, 20, 50),

                track_hdr_bg: Color32::from_rgb(238, 242, 248),
                track_hdr_active_bg: Color32::from_rgb(220, 230, 246),
                track_border: Color32::from_rgb(195, 202, 215),
                track_border_active: Color32::from_rgb(60, 100, 210),
                track_active_stripe: Color32::from_rgb(60, 100, 210),

                clip_bg: Color32::from_rgb(244, 246, 250),
                clip_bg_hidden: Color32::from_rgb(228, 232, 238),
                clip_active_frame_bg: Color32::from_rgb(226, 234, 248),
                clip_active_cell_bg: Color32::from_rgb(216, 228, 250),
                clip_hdr_bg: Color32::from_rgb(212, 218, 230),
                clip_hdr_active_layer_bg: Color32::from_rgb(180, 195, 225),
                clip_hdr_active_cell_bg: Color32::from_rgb(60, 100, 210),
                clip_hdr_text: Color32::from_rgb(40, 45, 60),
                clip_hdr_active_text: Color32::WHITE,

                thumb_bg: Color32::WHITE,
                thumb_border: Some(Color32::from_rgb(195, 202, 215)),
                clip_border: Color32::from_rgb(195, 202, 215),
                clip_border_active_frame: Color32::from_rgb(120, 150, 210),
                clip_border_active_cell: Color32::from_rgb(60, 100, 210),
            },
            Self::StudioDark | Self::System => TimelineColors {
                ruler_hdr_bg: Color32::from_rgb(24, 24, 24),
                ruler_hdr_stroke: Color32::from_rgb(48, 48, 48),
                ruler_cell_bg: Color32::from_rgb(24, 24, 24),
                ruler_cell_active_bg: Color32::from_rgb(44, 44, 44),
                ruler_playhead_bg: Color32::from_rgb(215, 140, 45),
                ruler_tick_stroke: Color32::from_rgb(48, 48, 48),
                ruler_text: Color32::from_rgb(175, 180, 190),
                ruler_text_active: Color32::WHITE,

                track_hdr_bg: Color32::from_rgb(28, 28, 28),
                track_hdr_active_bg: Color32::from_rgb(40, 40, 40),
                track_border: Color32::from_rgb(54, 54, 54),
                track_border_active: Color32::from_rgb(215, 140, 45),
                track_active_stripe: Color32::from_rgb(215, 140, 45),

                clip_bg: Color32::from_rgb(24, 24, 24),
                clip_bg_hidden: Color32::from_rgb(18, 18, 18),
                clip_active_frame_bg: Color32::from_rgb(36, 36, 36),
                clip_active_cell_bg: Color32::from_rgb(48, 48, 48),
                clip_hdr_bg: Color32::from_rgb(44, 44, 44),
                clip_hdr_active_layer_bg: Color32::from_rgb(58, 58, 58),
                clip_hdr_active_cell_bg: Color32::from_rgb(215, 140, 45),
                clip_hdr_text: Color32::from_rgb(220, 220, 220),
                clip_hdr_active_text: Color32::from_rgb(18, 18, 18),

                thumb_bg: Color32::from_rgb(18, 18, 18),
                thumb_border: None,
                clip_border: Color32::from_rgb(54, 54, 54),
                clip_border_active_frame: Color32::from_rgb(130, 130, 130),
                clip_border_active_cell: Color32::from_rgb(250, 195, 80),
            },
            _ => {
                let p = self.palette();
                let is_light = p.is_light;

                let clip_hdr_text = contrast_fg(p.bg_widget_inactive, p.text_primary);
                let clip_hdr_active_text = contrast_fg(p.selection_bg, Color32::WHITE);
                let ruler_text = contrast_fg(p.bg_panel, p.text_primary);
                let ruler_cell_active_bg = p.selection_bg;
                let ruler_text_active = contrast_fg(ruler_cell_active_bg, Color32::WHITE);

                TimelineColors {
                    ruler_hdr_bg: p.bg_panel,
                    ruler_hdr_stroke: p.border_subtle,
                    ruler_cell_bg: p.bg_panel,
                    ruler_cell_active_bg,
                    ruler_playhead_bg: p.border_focused,
                    ruler_tick_stroke: p.border_subtle,
                    ruler_text,
                    ruler_text_active,

                    track_hdr_bg: p.bg_panel,
                    track_hdr_active_bg: p.bg_widget_inactive,
                    track_border: p.border_subtle,
                    track_border_active: p.border_focused,
                    track_active_stripe: p.border_focused,

                    clip_bg: if is_light { p.bg_widget_inactive } else { p.bg_panel },
                    clip_bg_hidden: p.bg_backdrop,
                    clip_active_frame_bg: p.bg_widget_hovered,
                    clip_active_cell_bg: if is_light { Color32::WHITE } else { p.bg_widget_hovered },
                    clip_hdr_bg: p.bg_widget_inactive,
                    clip_hdr_active_layer_bg: p.bg_widget_hovered,
                    clip_hdr_active_cell_bg: p.selection_bg,
                    clip_hdr_text,
                    clip_hdr_active_text,

                    thumb_bg: if is_light { Color32::WHITE } else { p.bg_backdrop },
                    thumb_border: if is_light { Some(p.border_subtle) } else { None },
                    clip_border: p.border_subtle,
                    clip_border_active_frame: p.border_focused,
                    clip_border_active_cell: p.selection_bg,
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TimelineColors {
    pub ruler_hdr_bg: Color32,
    pub ruler_hdr_stroke: Color32,
    pub ruler_cell_bg: Color32,
    pub ruler_cell_active_bg: Color32,
    pub ruler_playhead_bg: Color32,
    pub ruler_tick_stroke: Color32,
    pub ruler_text: Color32,
    pub ruler_text_active: Color32,

    pub track_hdr_bg: Color32,
    pub track_hdr_active_bg: Color32,
    pub track_border: Color32,
    pub track_border_active: Color32,
    pub track_active_stripe: Color32,

    pub clip_bg: Color32,
    pub clip_bg_hidden: Color32,
    pub clip_active_frame_bg: Color32,
    pub clip_active_cell_bg: Color32,
    pub clip_hdr_bg: Color32,
    pub clip_hdr_active_layer_bg: Color32,
    pub clip_hdr_active_cell_bg: Color32,
    pub clip_hdr_text: Color32,
    pub clip_hdr_active_text: Color32,

    pub thumb_bg: Color32,
    pub thumb_border: Option<Color32>,
    pub clip_border: Color32,
    pub clip_border_active_frame: Color32,
    pub clip_border_active_cell: Color32,
}

/// Returns true if the slice starts with a valid TrueType or OpenType header magic.
pub fn is_valid_font_bytes(bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }
    let tag = &bytes[0..4];
    tag == b"\x00\x01\x00\x00"
        || tag == b"OTTO"
        || tag == b"true"
        || tag == b"typ1"
        || tag == b"ttcf"
}

/// If given a TrueType Collection (`.ttc`, header `ttcf`), extracts the first face (face 0)
/// into a standalone TrueType (`.ttf`) buffer.
pub fn ensure_ttf_bytes(bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() < 16 || &bytes[0..4] != b"ttcf" {
        return bytes;
    }
    let num_fonts = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    if num_fonts == 0 {
        return bytes;
    }
    let face0_offset = u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let Some(header_end) = face0_offset.checked_add(12) else {
        return bytes;
    };
    if header_end > bytes.len() {
        return bytes;
    }
    let num_tables =
        u16::from_be_bytes([bytes[face0_offset + 4], bytes[face0_offset + 5]]) as usize;
    let Some(table_bytes_len) = num_tables.checked_mul(16) else {
        return bytes;
    };
    let Some(dir_end) = header_end.checked_add(table_bytes_len) else {
        return bytes;
    };
    if dir_end > bytes.len() {
        return bytes;
    }

    let mut out = Vec::with_capacity(bytes.len() / 2);
    out.extend_from_slice(&bytes[face0_offset..header_end]);
    let records_pos = out.len();
    out.resize(records_pos + table_bytes_len, 0);

    for i in 0..num_tables {
        let rec_src = header_end + i * 16;
        let tag = &bytes[rec_src..rec_src + 4];
        let checksum = &bytes[rec_src + 4..rec_src + 8];
        let orig_offset = u32::from_be_bytes([
            bytes[rec_src + 8],
            bytes[rec_src + 9],
            bytes[rec_src + 10],
            bytes[rec_src + 11],
        ]) as usize;
        let length = u32::from_be_bytes([
            bytes[rec_src + 12],
            bytes[rec_src + 13],
            bytes[rec_src + 14],
            bytes[rec_src + 15],
        ]) as usize;

        let Some(orig_end) = orig_offset.checked_add(length) else {
            return bytes;
        };
        if orig_end > bytes.len() {
            return bytes;
        }
        let Ok(new_offset) = u32::try_from(out.len()) else {
            return bytes;
        };
        let Ok(len_u32) = u32::try_from(length) else {
            return bytes;
        };
        let rec_dst = records_pos + i * 16;
        out[rec_dst..rec_dst + 4].copy_from_slice(tag);
        out[rec_dst + 4..rec_dst + 8].copy_from_slice(checksum);
        out[rec_dst + 8..rec_dst + 12].copy_from_slice(&new_offset.to_be_bytes());
        out[rec_dst + 12..rec_dst + 16].copy_from_slice(&len_u32.to_be_bytes());

        out.extend_from_slice(&bytes[orig_offset..orig_end]);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn read_system_font_bytes(path: &str) -> Option<Vec<u8>> {
    #[cfg(target_os = "windows")]
    if let Some(stripped) = path.strip_prefix("C:\\Windows\\Fonts\\") {
        if let Ok(windir) = std::env::var("WINDIR") {
            let p = std::path::Path::new(&windir).join("Fonts").join(stripped);
            if let Ok(bytes) = std::fs::read(&p) {
                return Some(bytes);
            }
        }
        if let Ok(sysroot) = std::env::var("SystemRoot") {
            let p = std::path::Path::new(&sysroot).join("Fonts").join(stripped);
            if let Ok(bytes) = std::fs::read(&p) {
                return Some(bytes);
            }
        }
    }
    std::fs::read(path).ok()
}

#[cfg(not(target_arch = "wasm32"))]
struct CachedDesktopFont {
    key: &'static str,
    data: std::sync::Arc<FontData>,
    insert_front_prop: bool,
    insert_front_mono: bool,
    push_both: bool,
}

#[cfg(not(target_arch = "wasm32"))]
fn cached_desktop_fonts() -> &'static [CachedDesktopFont] {
    static CACHE: std::sync::OnceLock<Vec<CachedDesktopFont>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let mut loaded = Vec::new();
        let mut loaded_keys = std::collections::HashSet::new();

        // 1. Windows / Desktop system fonts for emoji and UI symbols
        if let Some(bytes) = read_system_font_bytes("C:\\Windows\\Fonts\\seguiemj.ttf") {
            loaded_keys.insert("seguiemj");
            loaded.push(CachedDesktopFont {
                key: "seguiemj",
                data: std::sync::Arc::new(FontData::from_owned(bytes)),
                insert_front_prop: false,
                insert_front_mono: false,
                push_both: true,
            });
        }

        // 2. Proportional UI fonts (Segoe UI, SF/Arial, DejaVu/Noto)
        for (font_key, path) in [
            ("sys_sans_win", "C:\\Windows\\Fonts\\segoeui.ttf"),
            ("sys_sans_mac", "/System/Library/Fonts/Supplemental/Arial.ttf"),
            ("sys_sans_linux_dejavu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
            ("sys_sans_linux_liberation", "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"),
            ("sys_sans_linux_noto", "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf"),
        ] {
            if let Some(raw) = read_system_font_bytes(path) {
                let ttf = ensure_ttf_bytes(raw);
                loaded_keys.insert(font_key);
                loaded.push(CachedDesktopFont {
                    key: font_key,
                    data: std::sync::Arc::new(FontData::from_owned(ttf)),
                    insert_front_prop: true,
                    insert_front_mono: false,
                    push_both: false,
                });
                break;
            }
        }

        // 3. CJK and Caucasus (Georgian / Armenian) system fonts on Desktop
        for (font_key, path) in [
            ("caucasus_sylfaen", "C:\\Windows\\Fonts\\sylfaen.ttf"),
            ("cjk_msyh", "C:\\Windows\\Fonts\\msyh.ttc"),
            ("cjk_msjh", "C:\\Windows\\Fonts\\msjh.ttc"),
            ("cjk_malgun", "C:\\Windows\\Fonts\\malgun.ttf"),
            ("cjk_mac_pingfang", "/System/Library/Fonts/PingFang.ttc"),
            ("cjk_mac_sdgothic", "/System/Library/Fonts/AppleSDGothicNeo.ttc"),
            ("cjk_mac_arial_unicode", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf"),
            ("cjk_linux_noto_ttc", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
            ("caucasus_linux_dejavu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
        ] {
            if let Some(raw) = read_system_font_bytes(path) {
                let ttf = ensure_ttf_bytes(raw);
                loaded_keys.insert(font_key);
                loaded.push(CachedDesktopFont {
                    key: font_key,
                    data: std::sync::Arc::new(FontData::from_owned(ttf)),
                    insert_front_prop: false,
                    insert_front_mono: false,
                    push_both: true,
                });
            }
        }

        // 4. Fallback to local web/fonts files if available on disk
        for (font_key, path) in [
            ("noto_sans_georgian", "web/fonts/NotoSansGeorgian-Regular.ttf"),
            ("noto_sans_armenian", "web/fonts/NotoSansArmenian-Regular.ttf"),
            ("noto_sans_ext", "web/fonts/NotoSans-Regular.ttf"),
        ] {
            if !loaded_keys.contains(font_key) {
                if let Ok(bytes) = std::fs::read(path) {
                    loaded.push(CachedDesktopFont {
                        key: font_key,
                        data: std::sync::Arc::new(FontData::from_owned(bytes)),
                        insert_front_prop: false,
                        insert_front_mono: false,
                        push_both: true,
                    });
                }
            }
        }

        loaded
    })
}

/// Configures fonts including Font Awesome 6 Solid for icons, system fonts, and web fonts.
pub fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "fa_solid".to_owned(),
        std::sync::Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/fa-solid-900.ttf"
        ))),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .push("fa_solid".to_owned());

    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push("fa_solid".to_owned());

    #[cfg(not(target_arch = "wasm32"))]
    {
        for entry in cached_desktop_fonts() {
            fonts
                .font_data
                .insert(entry.key.to_owned(), entry.data.clone());
            if entry.insert_front_prop {
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, entry.key.to_owned());
            }
            if entry.insert_front_mono {
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, entry.key.to_owned());
            }
            if entry.push_both {
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .push(entry.key.to_owned());
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .push(entry.key.to_owned());
            }
        }
    }

    // 5. Dynamically downloaded web fonts (WASM / runtime)
    for (font_key, font_bytes) in crate::web::get_all_installed_fonts() {
        let ttf = ensure_ttf_bytes(font_bytes);
        if is_valid_font_bytes(&ttf) {
            fonts
                .font_data
                .insert(font_key.clone(), std::sync::Arc::new(FontData::from_owned(ttf)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .push(font_key.clone());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push(font_key);
        }
    }

    ctx.set_fonts(fonts);
}

/// Loads the application logo texture from embedded assets (`assets/icon.ico`).
pub fn load_app_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../assets/icon.ico");
    let dyn_img = image::load_from_memory(bytes).ok()?;
    let rgba = dyn_img.to_rgba8();
    let dims = [rgba.width() as usize, rgba.height() as usize];
    let color_img = egui::ColorImage::from_rgba_unmultiplied(dims, rgba.as_flat_samples().as_slice());
    Some(ctx.load_texture("onianvil_app_logo", color_img, egui::TextureOptions::LINEAR))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_themes_apply_and_have_valid_keys() {
        let ctx = egui::Context::default();
        for theme in AppTheme::ALL {
            let key = theme.i18n_key();
            assert!(!key.is_empty());
            theme.apply(&ctx);

            // Verify strong text color contrasts with panel background across all themes
            let is_panel_dark = is_dark_color(ctx.global_style().visuals.panel_fill);
            let is_strong_dark = is_dark_color(ctx.global_style().visuals.strong_text_color());
            assert_ne!(
                is_panel_dark, is_strong_dark,
                "Theme {:?} strong text color has insufficient contrast with panel background!",
                theme
            );

            let tc = theme.timeline_colors();
            // Verify active cell header text contrasts with active cell header background
            let is_hdr_dark = is_dark_color(tc.clip_hdr_active_cell_bg);
            let is_text_dark = is_dark_color(tc.clip_hdr_active_text);
            assert_ne!(
                is_hdr_dark, is_text_dark,
                "Theme {:?} active clip header text has insufficient contrast with header background!",
                theme
            );

            // Verify active frame text in ruler contrasts with cell
            let is_ruler_dark = is_dark_color(tc.ruler_cell_active_bg);
            let is_ruler_text_dark = is_dark_color(tc.ruler_text_active);
            assert_ne!(
                is_ruler_dark, is_ruler_text_dark,
                "Theme {:?} active ruler text has insufficient contrast with ruler cell background!",
                theme
            );
        }
    }

    #[test]
    fn test_all_themes_meet_wcag_aa_contrast_and_system_light_timeline() {
        let ctx = egui::Context::default();
        for theme in AppTheme::ALL {
            if theme == AppTheme::System {
                continue;
            }
            theme.apply(&ctx);
            let vis = ctx.global_style().visuals.clone();
            let pairs = [
                ("noninteractive", vis.panel_fill, vis.widgets.noninteractive.fg_stroke.color),
                ("inactive", vis.widgets.inactive.bg_fill, vis.widgets.inactive.fg_stroke.color),
                ("hovered", vis.widgets.hovered.bg_fill, vis.widgets.hovered.fg_stroke.color),
                ("active", vis.widgets.active.bg_fill, vis.widgets.active.fg_stroke.color),
                ("open", vis.widgets.open.bg_fill, vis.widgets.open.fg_stroke.color),
                ("selection", vis.selection.bg_fill, vis.selection.stroke.color),
                ("warn", vis.panel_fill, vis.warn_fg_color),
                ("error", vis.panel_fill, vis.error_fg_color),
                ("link", vis.panel_fill, vis.hyperlink_color),
            ];
            for (state, bg, fg) in pairs {
                let ratio = contrast_ratio(bg, fg);
                assert!(
                    ratio >= 4.5,
                    "Theme {:?} state '{}' contrast {:.2} < 4.5 (bg={:?}, fg={:?})",
                    theme, state, ratio, bg, fg
                );
            }
        }
        assert_eq!(
            AppTheme::System.timeline_colors_for_visuals(false).ruler_cell_bg,
            AppTheme::StudioLight.timeline_colors().ruler_cell_bg
        );
        assert_eq!(
            AppTheme::System.timeline_colors_for_visuals(true).ruler_cell_bg,
            AppTheme::StudioDark.timeline_colors().ruler_cell_bg
        );
    }

    #[test]
    fn test_ensure_ttf_bytes_handles_malformed_ttc_safely() {
        let truncated = b"ttcf\x00\x01\x00\x00\x00\x00\x00\x01\xff\xff\xff\xff".to_vec();
        assert_eq!(ensure_ttf_bytes(truncated.clone()), truncated);
    }
}
