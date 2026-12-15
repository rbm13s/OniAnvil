use crate::model::palette::nearest_palette_color_rgb;
use image::{Rgba, RgbaImage};
use std::f32::consts::TAU;

/// Built-in pixel-perfect bitmap font styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PixelFontStyle {
    Classic5x7,
    Compact3x5,
    Bold7x7,
}

impl PixelFontStyle {
    pub const ALL: [Self; 3] = [Self::Classic5x7, Self::Compact3x5, Self::Bold7x7];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Classic5x7 => "modal.styled_text.font.classic",
            Self::Compact3x5 => "modal.styled_text.font.compact",
            Self::Bold7x7 => "modal.styled_text.font.bold",
        }
    }

    pub fn glyph_dims(self) -> (u32, u32) {
        match self {
            Self::Classic5x7 => (5, 7),
            Self::Compact3x5 => (3, 5),
            Self::Bold7x7 => (6, 7),
        }
    }
}

/// Horizontal text alignment for multi-line pixel text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl TextAlign {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Left => "modal.styled_text.align.left",
            Self::Center => "modal.styled_text.align.center",
            Self::Right => "modal.styled_text.align.right",
        }
    }
}

/// Built-in visual style presets for Styled Pixel Text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PixelTextPreset {
    ArcadeGold,
    RpgDialog,
    CyberNeon,
    DamagePop,
    StoneCarved,
}

impl PixelTextPreset {
    pub const ALL: [Self; 5] = [
        Self::ArcadeGold,
        Self::RpgDialog,
        Self::CyberNeon,
        Self::DamagePop,
        Self::StoneCarved,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::ArcadeGold => "modal.styled_text.preset.arcade_gold",
            Self::RpgDialog => "modal.styled_text.preset.rpg_dialog",
            Self::CyberNeon => "modal.styled_text.preset.cyber_neon",
            Self::DamagePop => "modal.styled_text.preset.damage_pop",
            Self::StoneCarved => "modal.styled_text.preset.stone_carved",
        }
    }
}

/// Configuration for the Styled Pixel Text generator.
#[derive(Clone, Debug, PartialEq)]
pub struct StyledTextParams {
    pub text: String,
    pub preset: PixelTextPreset,
    pub font: PixelFontStyle,
    pub align: TextAlign,
    pub scale: u32,
    pub letter_spacing: i32,
    pub line_spacing: i32,
    /// Normalized `[x, y]` anchor position in `0.0..=1.0`.
    pub pos: [f32; 2],
    pub use_gradient: bool,
    pub dither_gradient: bool,
    pub color_top: [u8; 3],
    pub color_bottom: [u8; 3],
    pub outline_size: u32,
    pub outline_color: [u8; 3],
    pub shadow_offset: [i32; 2],
    pub shadow_color: [u8; 3],
    /// Optional wave animation amplitude in pixels (`0.0` = static single frame).
    pub wave_amplitude: f32,
    pub frame_count: usize,
    pub use_palette: bool,
    pub bake_to_new_layer: bool,
    pub append_frames: bool,
}

impl Default for StyledTextParams {
    fn default() -> Self {
        Self::from_preset(PixelTextPreset::ArcadeGold)
    }
}

impl StyledTextParams {
    pub fn from_preset(preset: PixelTextPreset) -> Self {
        let base = Self {
            text: "LEVEL UP!".to_string(),
            preset,
            font: PixelFontStyle::Bold7x7,
            align: TextAlign::Center,
            scale: 1,
            letter_spacing: 1,
            line_spacing: 2,
            pos: [0.5, 0.5],
            use_gradient: true,
            dither_gradient: false,
            color_top: [255, 248, 160],
            color_bottom: [232, 120, 24],
            outline_size: 1,
            outline_color: [40, 18, 12],
            shadow_offset: [1, 2],
            shadow_color: [16, 10, 20],
            wave_amplitude: 0.0,
            frame_count: 8,
            use_palette: false,
            bake_to_new_layer: true,
            append_frames: true,
        };
        match preset {
            PixelTextPreset::ArcadeGold => base,
            PixelTextPreset::RpgDialog => Self {
                font: PixelFontStyle::Classic5x7,
                use_gradient: false,
                color_top: [255, 255, 255],
                color_bottom: [220, 225, 240],
                outline_size: 1,
                outline_color: [18, 18, 28],
                shadow_offset: [1, 1],
                shadow_color: [10, 10, 18],
                ..base
            },
            PixelTextPreset::CyberNeon => Self {
                font: PixelFontStyle::Bold7x7,
                use_gradient: true,
                dither_gradient: true,
                color_top: [95, 250, 255],
                color_bottom: [255, 70, 210],
                outline_size: 1,
                outline_color: [38, 14, 72],
                shadow_offset: [0, 2],
                shadow_color: [90, 20, 140],
                ..base
            },
            PixelTextPreset::DamagePop => Self {
                font: PixelFontStyle::Compact3x5,
                scale: 2,
                use_gradient: true,
                color_top: [255, 235, 80],
                color_bottom: [235, 35, 35],
                outline_size: 1,
                outline_color: [28, 8, 8],
                shadow_offset: [2, 2],
                shadow_color: [12, 6, 12],
                ..base
            },
            PixelTextPreset::StoneCarved => Self {
                font: PixelFontStyle::Bold7x7,
                use_gradient: true,
                dither_gradient: true,
                color_top: [218, 222, 228],
                color_bottom: [110, 118, 130],
                outline_size: 1,
                outline_color: [42, 46, 54],
                shadow_offset: [1, 2],
                shadow_color: [22, 24, 30],
                ..base
            },
        }
    }
}

/// 5x7 retro bitmap glyph rows (top to bottom, bit 4 is leftmost pixel).
fn glyph_5x7(ch: char) -> [u8; 7] {
    let upper = ch.to_uppercase().next().unwrap_or(ch);
    match upper {
        ' ' => [0, 0, 0, 0, 0, 0, 0],
        'A' | 'А' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' | 'В' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' | 'С' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' | 'Е' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'Ё' => [0b01010, 0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' | 'Н' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' | 'К' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' | 'М' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | 'О' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' | 'Р' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' | 'Т' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' | 'Х' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        // Cyrillic unique glyphs
        'Б' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Г' => [0b11111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000],
        'Д' => [0b00110, 0b01010, 0b01010, 0b01010, 0b01010, 0b11111, 0b10001],
        'Ж' => [0b10101, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b10101],
        'З' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        'И' => [0b10001, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b10001],
        'Й' => [0b01110, 0b00000, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001],
        'Л' => [0b00111, 0b01001, 0b01001, 0b01001, 0b01001, 0b01001, 0b10001],
        'П' => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001],
        'У' => [0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b10001, 0b01110],
        'Ф' => [0b00100, 0b01110, 0b10101, 0b10101, 0b01110, 0b00100, 0b00100],
        'Ц' => [0b10010, 0b10010, 0b10010, 0b10010, 0b10010, 0b11111, 0b00001],
        'Ч' => [0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b00001],
        'Ш' => [0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b11111],
        'Щ' => [0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b11111, 0b00001],
        'Ъ' => [0b11000, 0b01000, 0b01000, 0b01110, 0b01001, 0b01001, 0b01110],
        'Ы' => [0b10001, 0b10001, 0b10001, 0b11101, 0b10101, 0b10101, 0b11101],
        'Ь' => [0b10000, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Э' => [0b01110, 0b10001, 0b00001, 0b01111, 0b00001, 0b10001, 0b01110],
        'Ю' => [0b10010, 0b10101, 0b10101, 0b11101, 0b10101, 0b10101, 0b10010],
        'Я' => [0b01111, 0b10001, 0b10001, 0b01111, 0b00101, 0b01001, 0b10001],
        // Digits
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        // Punctuation
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        ';' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b01000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '[' => [0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110],
        ']' => [0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110],
        '\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
        '"' => [0b01010, 0b01010, 0b01010, 0b00000, 0b00000, 0b00000, 0b00000],
        '#' => [0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '&' => [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101],
        '*' => [0b00000, 0b10101, 0b01110, 0b11111, 0b01110, 0b10101, 0b00000],
        '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        '@' => [0b01110, 0b10001, 0b10111, 0b10101, 0b10110, 0b10000, 0b01110],
        _ => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11111],
    }
}

/// 3x5 ultra-compact bitmap glyph rows (bit 2 is leftmost pixel).
fn glyph_3x5(ch: char) -> [u8; 5] {
    let upper = ch.to_uppercase().next().unwrap_or(ch);
    match upper {
        ' ' => [0, 0, 0, 0, 0],
        'A' | 'А' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' | 'В' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' | 'С' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' | 'Е' | 'Ё' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        'H' | 'Н' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        'K' | 'К' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' | 'М' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b110, 0b101, 0b101, 0b101, 0b101],
        'O' | 'О' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' | 'Р' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        'T' | 'Т' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' | 'Х' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b110, 0b001, 0b010, 0b100, 0b111],
        '3' => [0b110, 0b001, 0b010, 0b001, 0b110],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b110, 0b001, 0b110],
        '6' => [0b011, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b110],
        '!' => [0b010, 0b010, 0b010, 0b000, 0b010],
        '?' => [0b110, 0b001, 0b010, 0b000, 0b010],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        ',' => [0b000, 0b000, 0b000, 0b010, 0b100],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        _ => [0b111, 0b101, 0b101, 0b101, 0b111],
    }
}

fn glyph_pixel_on(font: PixelFontStyle, ch: char, gx: u32, gy: u32) -> bool {
    match font {
        PixelFontStyle::Classic5x7 => {
            let rows = glyph_5x7(ch);
            ((rows[gy as usize] >> (4 - gx)) & 1) != 0
        }
        PixelFontStyle::Compact3x5 => {
            let rows = glyph_3x5(ch);
            ((rows[gy as usize] >> (2 - gx)) & 1) != 0
        }
        PixelFontStyle::Bold7x7 => {
            let rows = glyph_5x7(ch);
            let row = rows[gy as usize] as u16;
            // Bold stroke: thicken horizontally by 1px in a 6px cell.
            let bold_row = (row << 1) | row;
            ((bold_row >> (5 - gx)) & 1) != 0
        }
    }
}

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    let v = a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0);
    v.round().clamp(0.0, 255.0) as u8
}

fn snap_if_needed(rgb: [u8; 3], use_palette: bool, palette: &[[u8; 4]]) -> [u8; 4] {
    let px = [rgb[0], rgb[1], rgb[2], 255];
    if use_palette && !palette.is_empty() {
        let s = nearest_palette_color_rgb(px, palette);
        [s[0], s[1], s[2], 255]
    } else {
        px
    }
}

/// Renders a single frame of Styled Pixel Text at normalized animation `phase` (`0.0..1.0`).
pub fn render_styled_text_frame(
    source: &RgbaImage,
    params: &StyledTextParams,
    palette: &[[u8; 4]],
    phase: f32,
    composite_on_source: bool,
) -> RgbaImage {
    let (w, h) = source.dimensions();
    let mut out = if composite_on_source {
        source.clone()
    } else {
        RgbaImage::new(w, h)
    };
    if w == 0 || h == 0 || params.text.is_empty() {
        return out;
    }

    let (gw, gh) = params.font.glyph_dims();
    let scale = params.scale.clamp(1, 6);
    let char_w = (gw * scale) as i32;
    let char_h = (gh * scale) as i32;
    let letter_sp = params.letter_spacing.clamp(0, 8) * scale as i32;
    let line_sp = params.line_spacing.clamp(0, 12) * scale as i32;

    let lines: Vec<Vec<char>> = params
        .text
        .lines()
        .map(|l| l.chars().collect())
        .collect();
    if lines.is_empty() {
        return out;
    }

    let line_widths: Vec<i32> = lines
        .iter()
        .map(|chars| {
            if chars.is_empty() {
                0
            } else {
                let n = chars.len() as i32;
                n * char_w + (n - 1) * letter_sp
            }
        })
        .collect();

    let max_line_w = line_widths.iter().copied().max().unwrap_or(0);
    let total_h = (lines.len() as i32) * char_h + ((lines.len() as i32) - 1) * line_sp;

    let anchor_x = (params.pos[0] * w as f32).round() as i32;
    let anchor_y = (params.pos[1] * h as f32).round() as i32;
    let block_x0 = anchor_x - max_line_w / 2;
    let block_y0 = anchor_y - total_h / 2;

    let wi = w as usize;
    let hi = h as usize;
    let mut fill_mask = vec![false; wi * hi];
    let mut grad_t = vec![0.0f32; wi * hi];

    let mut global_char_idx = 0usize;
    for (line_idx, chars) in lines.iter().enumerate() {
        let lw = line_widths[line_idx];
        let line_x0 = match params.align {
            TextAlign::Left => block_x0,
            TextAlign::Center => block_x0 + (max_line_w - lw) / 2,
            TextAlign::Right => block_x0 + (max_line_w - lw),
        };
        let line_y0 = block_y0 + (line_idx as i32) * (char_h + line_sp);

        for (ci, &ch) in chars.iter().enumerate() {
            let cx = line_x0 + (ci as i32) * (char_w + letter_sp);
            let wave_dy = if params.wave_amplitude > 0.01 {
                ((phase * TAU + global_char_idx as f32 * 0.85).sin() * params.wave_amplitude)
                    .round() as i32
            } else {
                0
            };
            let cy = line_y0 + wave_dy;
            global_char_idx += 1;

            for gy in 0..gh {
                let row_t = if gh > 1 {
                    gy as f32 / (gh - 1) as f32
                } else {
                    0.0
                };
                for gx in 0..gw {
                    if !glyph_pixel_on(params.font, ch, gx, gy) {
                        continue;
                    }
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = cx + (gx * scale + sx) as i32;
                            let py = cy + (gy * scale + sy) as i32;
                            if px >= 0 && py >= 0 && px < w as i32 && py < h as i32 {
                                let idx = (py as usize) * wi + (px as usize);
                                fill_mask[idx] = true;
                                grad_t[idx] = row_t;
                            }
                        }
                    }
                }
            }
        }
    }

    // Build outline mask (if enabled)
    let outline_r = params.outline_size.min(2) as i32;
    let mut outline_mask = vec![false; wi * hi];
    if outline_r > 0 {
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                if !fill_mask[(y as usize) * wi + (x as usize)] {
                    continue;
                }
                for dy in -outline_r..=outline_r {
                    for dx in -outline_r..=outline_r {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        if outline_r == 2 && dx.abs() == 2 && dy.abs() == 2 {
                            continue; // rounded 2px pixel-art corner
                        }
                        let nx = x + dx;
                        let ny = y + dy;
                        if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                            let nidx = (ny as usize) * wi + (nx as usize);
                            if !fill_mask[nidx] {
                                outline_mask[nidx] = true;
                            }
                        }
                    }
                }
            }
        }
    }

    // 1. Draw drop shadow (under outline and fill)
    let sh_dx = params.shadow_offset[0].clamp(-6, 6);
    let sh_dy = params.shadow_offset[1].clamp(-6, 6);
    if sh_dx != 0 || sh_dy != 0 {
        let sh_rgba = snap_if_needed(params.shadow_color, params.use_palette, palette);
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let idx = (y as usize) * wi + (x as usize);
                if fill_mask[idx] || outline_mask[idx] {
                    let sx = x + sh_dx;
                    let sy = y + sh_dy;
                    if sx >= 0 && sy >= 0 && sx < w as i32 && sy < h as i32 {
                        out.put_pixel(sx as u32, sy as u32, Rgba(sh_rgba));
                    }
                }
            }
        }
    }

    // 2. Draw outline
    if outline_r > 0 {
        let out_rgba = snap_if_needed(params.outline_color, params.use_palette, palette);
        for y in 0..h {
            for x in 0..w {
                if outline_mask[(y as usize) * wi + (x as usize)] {
                    out.put_pixel(x, y, Rgba(out_rgba));
                }
            }
        }
    }

    // 3. Draw fill (solid or vertical gradient with optional Bayer 2x2 dithering)
    const BAYER2X2: [[f32; 2]; 2] = [[0.0, 0.5], [0.75, 0.25]];
    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * wi + (x as usize);
            if !fill_mask[idx] {
                continue;
            }
            let rgb = if params.use_gradient {
                let t = grad_t[idx];
                if params.dither_gradient {
                    let thresh = BAYER2X2[(y & 1) as usize][(x & 1) as usize];
                    if t > thresh {
                        params.color_bottom
                    } else {
                        params.color_top
                    }
                } else {
                    [
                        lerp_u8(params.color_top[0], params.color_bottom[0], t),
                        lerp_u8(params.color_top[1], params.color_bottom[1], t),
                        lerp_u8(params.color_top[2], params.color_bottom[2], t),
                    ]
                }
            } else {
                params.color_top
            };
            let px = snap_if_needed(rgb, params.use_palette, palette);
            out.put_pixel(x, y, Rgba(px));
        }
    }

    out
}

/// Generates 1 static frame (if `wave_amplitude == 0`) or a seamless wave loop of `frame_count` frames.
pub fn generate_styled_text_frames(
    source: &RgbaImage,
    params: &StyledTextParams,
    palette: &[[u8; 4]],
    composite_on_source: bool,
) -> Vec<RgbaImage> {
    let count = if params.wave_amplitude > 0.01 {
        params.frame_count.clamp(1, 32)
    } else {
        1
    };
    let mut frames = Vec::with_capacity(count);
    for i in 0..count {
        let phase = i as f32 / count as f32;
        frames.push(render_styled_text_frame(
            source,
            params,
            palette,
            phase,
            composite_on_source,
        ));
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_styled_text_zero_dims_and_empty_text_safe() {
        let empty = RgbaImage::new(0, 0);
        let params = StyledTextParams::default();
        let frames = generate_styled_text_frames(&empty, &params, &[], false);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].dimensions(), (0, 0));

        let blank = RgbaImage::new(32, 32);
        let empty_text = StyledTextParams {
            text: String::new(),
            ..StyledTextParams::default()
        };
        let out = render_styled_text_frame(&blank, &empty_text, &[], 0.0, false);
        assert!(out.pixels().all(|p| p.0[3] == 0));
    }

    #[test]
    fn test_styled_text_renders_latin_and_cyrillic_with_outline_and_shadow() {
        let blank = RgbaImage::new(96, 48);
        let params = StyledTextParams {
            text: "HI\nПРИВЕТ!".to_string(),
            font: PixelFontStyle::Classic5x7,
            outline_size: 1,
            outline_color: [10, 20, 30],
            shadow_offset: [1, 2],
            shadow_color: [40, 50, 60],
            use_gradient: false,
            color_top: [250, 240, 200],
            ..StyledTextParams::default()
        };
        let img = render_styled_text_frame(&blank, &params, &[], 0.0, false);
        let mut fill_px = 0usize;
        let mut outline_px = 0usize;
        let mut shadow_px = 0usize;
        for p in img.pixels() {
            if p.0 == [250, 240, 200, 255] {
                fill_px += 1;
            } else if p.0 == [10, 20, 30, 255] {
                outline_px += 1;
            } else if p.0 == [40, 50, 60, 255] {
                shadow_px += 1;
            }
        }
        assert!(fill_px > 40, "Expected rendered fill pixels, got {fill_px}");
        assert!(outline_px > 40, "Expected rendered outline pixels, got {outline_px}");
        assert!(shadow_px > 20, "Expected rendered shadow pixels, got {shadow_px}");
    }

    #[test]
    fn test_styled_text_strict_palette_quantization() {
        let blank = RgbaImage::new(64, 32);
        let palette = [
            [15, 15, 25, 255],
            [200, 120, 40, 255],
            [255, 245, 180, 255],
        ];
        let params = StyledTextParams {
            text: "TEST".to_string(),
            use_palette: true,
            ..StyledTextParams::default()
        };
        let img = render_styled_text_frame(&blank, &params, &palette, 0.0, false);
        let mut opaque = 0usize;
        for p in img.pixels() {
            if p.0[3] > 0 {
                opaque += 1;
                assert!(
                    palette.contains(&p.0),
                    "Opaque text pixel {:?} must strictly belong to active palette",
                    p.0
                );
            }
        }
        assert!(opaque > 0);
    }

    #[test]
    fn test_styled_text_wave_loop_seamless_periodicity() {
        let blank = RgbaImage::new(64, 32);
        let params = StyledTextParams {
            text: "WAVE".to_string(),
            wave_amplitude: 2.5,
            frame_count: 8,
            ..StyledTextParams::default()
        };
        let f0 = render_styled_text_frame(&blank, &params, &[], 0.0, false);
        let f1 = render_styled_text_frame(&blank, &params, &[], 1.0, false);
        assert_eq!(f0.as_raw(), f1.as_raw(), "Wave loop must be seamless at phase 0 == 1");
    }
}
