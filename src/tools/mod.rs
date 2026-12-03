pub mod fill;
pub mod filters;
pub mod selection;
pub mod shapes;
pub mod stroke;
pub mod transforms;

pub use selection::SelectionMode;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ToolKind {
    #[default]
    Pencil,
    Eraser,
    Eyedropper,
    FloodFill,
    Gradient,
    Line,
    Curve,
    Rectangle,
    Ellipse,
    DitherBrush,
    Shading,
    Spray,
    Smudge,
    Scatter,
    RectSelect,
    Lasso,
    MagicWand,
    PivotPoint,
}

impl ToolKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Pencil => crate::theme::FA_PENCIL,
            Self::Eraser => crate::theme::FA_ERASER,
            Self::Eyedropper => crate::theme::FA_EYEDROPPER,
            Self::FloodFill => crate::theme::FA_FLOOD_FILL,
            Self::Gradient => crate::theme::FA_GRADIENT,
            Self::Line => crate::theme::FA_LINE,
            Self::Curve => crate::theme::FA_CURVE,
            Self::Rectangle => crate::theme::FA_RECTANGLE,
            Self::Ellipse => crate::theme::FA_ELLIPSE,
            Self::DitherBrush => crate::theme::FA_DITHER,
            Self::Shading => crate::theme::FA_SHADING,
            Self::Spray => crate::theme::FA_SPRAY,
            Self::Smudge => crate::theme::FA_SMUDGE,
            Self::Scatter => crate::theme::FA_SCATTER,
            Self::RectSelect => crate::theme::FA_RECT_SELECT,
            Self::Lasso => crate::theme::FA_LASSO,
            Self::MagicWand => crate::theme::FA_MAGIC_WAND,
            Self::PivotPoint => crate::theme::FA_PIVOT,
        }
    }

    pub fn i18n_name_key(self) -> &'static str {
        match self {
            Self::Pencil => "tools.pencil",
            Self::Eraser => "tools.eraser",
            Self::Eyedropper => "tools.eyedropper",
            Self::FloodFill => "tools.fill",
            Self::Gradient => "tools.gradient",
            Self::Line => "tools.line",
            Self::Curve => "tools.curve",
            Self::Rectangle => "tools.rect",
            Self::Ellipse => "tools.ellipse",
            Self::DitherBrush => "tools.dither",
            Self::Shading => "tools.shading",
            Self::Spray => "tools.spray",
            Self::Smudge => "tools.smudge",
            Self::Scatter => "tools.scatter",
            Self::RectSelect => "tools.select_rect",
            Self::Lasso => "tools.lasso",
            Self::MagicWand => "tools.magic_wand",
            Self::PivotPoint => "tools.pivot",
        }
    }

    pub fn i18n_title_key(self) -> &'static str {
        match self {
            Self::Pencil => "tools.pencil.title",
            Self::Eraser => "tools.eraser.title",
            Self::Eyedropper => "tools.eyedropper.title",
            Self::FloodFill => "tools.fill.title",
            Self::Gradient => "tools.gradient.title",
            Self::Line => "tools.line.title",
            Self::Curve => "tools.curve.title",
            Self::Rectangle => "tools.rect.title",
            Self::Ellipse => "tools.ellipse.title",
            Self::DitherBrush => "tools.dither.title",
            Self::Shading => "tools.shading.title",
            Self::Spray => "tools.spray.title",
            Self::Smudge => "tools.smudge.title",
            Self::Scatter => "tools.scatter.title",
            Self::RectSelect => "tools.select_rect.title",
            Self::Lasso => "tools.lasso.title",
            Self::MagicWand => "tools.magic_wand.title",
            Self::PivotPoint => "tools.pivot.title",
        }
    }

    pub fn i18n_short_key(self) -> &'static str {
        match self {
            Self::Pencil => "tools.pencil.short",
            Self::Eraser => "tools.eraser.short",
            Self::Eyedropper => "tools.eyedropper.short",
            Self::FloodFill => "tools.fill.short",
            Self::Gradient => "tools.gradient.short",
            Self::Line => "tools.line.short",
            Self::Curve => "tools.curve.short",
            Self::Rectangle => "tools.rect.short",
            Self::Ellipse => "tools.ellipse.short",
            Self::DitherBrush => "tools.dither.short",
            Self::Shading => "tools.shading.short",
            Self::Spray => "tools.spray.short",
            Self::Smudge => "tools.smudge.short",
            Self::Scatter => "tools.scatter.short",
            Self::RectSelect => "tools.select_rect.short",
            Self::Lasso => "tools.lasso.short",
            Self::MagicWand => "tools.magic_wand.short",
            Self::PivotPoint => "tools.pivot.short",
        }
    }

    pub const ALL: [ToolKind; 18] = [
        ToolKind::Pencil,
        ToolKind::Eraser,
        ToolKind::Eyedropper,
        ToolKind::FloodFill,
        ToolKind::Gradient,
        ToolKind::Line,
        ToolKind::Curve,
        ToolKind::Rectangle,
        ToolKind::Ellipse,
        ToolKind::DitherBrush,
        ToolKind::Shading,
        ToolKind::Spray,
        ToolKind::Smudge,
        ToolKind::Scatter,
        ToolKind::RectSelect,
        ToolKind::Lasso,
        ToolKind::MagicWand,
        ToolKind::PivotPoint,
    ];

    pub fn supports_brush_size(self) -> bool {
        match self {
            Self::Pencil
            | Self::Eraser
            | Self::DitherBrush
            | Self::Shading
            | Self::Spray
            | Self::Smudge
            | Self::Scatter
            | Self::Line
            | Self::Curve
            | Self::Rectangle
            | Self::Ellipse => true,
            Self::Eyedropper
            | Self::FloodFill
            | Self::Gradient
            | Self::MagicWand
            | Self::RectSelect
            | Self::Lasso
            | Self::PivotPoint => false,
        }
    }

    pub fn effective_brush_size(self, brush_size: u32) -> u32 {
        if self.supports_brush_size() {
            brush_size
        } else {
            1
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SymmetryMode {
    #[default]
    None,
    Horizontal,
    Vertical,
    Quad,
    DiagonalMain,
    DiagonalAnti,
    Octal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DitherPattern {
    #[default]
    Checker50,
    Sparse25,
    HorizontalLines,
    VerticalLines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
    Angular,
    Diamond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GradientDither {
    #[default]
    None,
    Bayer4x4,
    Bayer8x8,
    Dither50,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomBrush {
    pub pixels: Vec<((i32, i32), [u8; 4])>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolPreset {
    pub name: String,
    pub tool: ToolKind,
    pub brush_size: u32,
    pub pixel_perfect: bool,
    #[serde(default = "default_spray_density")]
    pub spray_density: f32,
    #[serde(default = "default_smudge_strength")]
    pub smudge_strength: f32,
    #[serde(default = "default_scatter_radius")]
    pub scatter_radius: u32,
    #[serde(default)]
    pub stabilizer: f32,
    #[serde(default)]
    pub dither_pattern: DitherPattern,
    #[serde(default)]
    pub pressure_size: bool,
    #[serde(default)]
    pub pressure_opacity: bool,
    #[serde(default)]
    pub rotate_stamp_to_stroke: bool,
}

impl ToolPreset {
    pub fn builtin_presets() -> Vec<ToolPreset> {
        vec![
            ToolPreset {
                name: "Pixel Crisp 1px".to_string(),
                tool: ToolKind::Pencil,
                brush_size: 1,
                pixel_perfect: true,
                spray_density: 0.30,
                smudge_strength: 0.60,
                scatter_radius: 4,
                stabilizer: 0.0,
                dither_pattern: DitherPattern::Checker50,
                pressure_size: false,
                pressure_opacity: false,
                rotate_stamp_to_stroke: false,
            },
            ToolPreset {
                name: "Smooth Ink".to_string(),
                tool: ToolKind::Pencil,
                brush_size: 3,
                pixel_perfect: false,
                spray_density: 0.30,
                smudge_strength: 0.60,
                scatter_radius: 4,
                stabilizer: 0.65,
                dither_pattern: DitherPattern::Checker50,
                pressure_size: true,
                pressure_opacity: false,
                rotate_stamp_to_stroke: false,
            },
            ToolPreset {
                name: "Airbrush Spray".to_string(),
                tool: ToolKind::Spray,
                brush_size: 6,
                pixel_perfect: false,
                spray_density: 0.28,
                smudge_strength: 0.60,
                scatter_radius: 4,
                stabilizer: 0.25,
                dither_pattern: DitherPattern::Checker50,
                pressure_size: false,
                pressure_opacity: true,
                rotate_stamp_to_stroke: false,
            },
            ToolPreset {
                name: "Soft Smudge".to_string(),
                tool: ToolKind::Smudge,
                brush_size: 3,
                pixel_perfect: false,
                spray_density: 0.30,
                smudge_strength: 0.65,
                scatter_radius: 4,
                stabilizer: 0.30,
                dither_pattern: DitherPattern::Checker50,
                pressure_size: false,
                pressure_opacity: true,
                rotate_stamp_to_stroke: false,
            },
            ToolPreset {
                name: "Texture Scatter".to_string(),
                tool: ToolKind::Scatter,
                brush_size: 2,
                pixel_perfect: false,
                spray_density: 0.30,
                smudge_strength: 0.60,
                scatter_radius: 5,
                stabilizer: 0.0,
                dither_pattern: DitherPattern::Checker50,
                pressure_size: false,
                pressure_opacity: false,
                rotate_stamp_to_stroke: true,
            },
        ]
    }

    pub fn builtin_i18n_key(&self) -> Option<&'static str> {
        match self.name.as_str() {
            "Pixel Crisp 1px" => Some("preset.pixel_crisp"),
            "Smooth Ink" => Some("preset.smooth_ink"),
            "Airbrush Spray" => Some("preset.airbrush_spray"),
            "Soft Smudge" => Some("preset.soft_smudge"),
            "Texture Scatter" => Some("preset.texture_scatter"),
            _ => None,
        }
    }

    pub fn display_name<'a>(&'a self, i18n: &'a crate::i18n::I18n) -> &'a str {
        match self.builtin_i18n_key() {
            Some(key) => i18n.tr(key),
            None => &self.name,
        }
    }
}

fn default_spray_density() -> f32 {
    0.30
}
fn default_smudge_strength() -> f32 {
    0.60
}
fn default_scatter_radius() -> u32 {
    4
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSettings {
    pub active_tool: ToolKind,
    pub fg_color: [u8; 4],
    pub bg_color: [u8; 4],
    pub brush_size: u32,
    pub pixel_perfect: bool,
    #[serde(default)]
    pub eraser_pixel_perfect: bool,
    pub lock_alpha: bool,
    pub symmetry: SymmetryMode,
    pub dither_pattern: DitherPattern,
    pub filled_shape: bool,
    pub wand_global: bool,
    pub wrap_around: bool,
    pub batch_mode: bool,
    pub two_columns: bool,
    #[serde(skip)]
    pub custom_brush: Option<CustomBrush>,
    #[serde(skip)]
    pub click_outline_mode: bool,
    pub gradient_kind: GradientKind,
    pub gradient_dither: GradientDither,
    pub tolerance: u8,
    pub selection_mode: SelectionMode,
    #[serde(default = "default_spray_density")]
    pub spray_density: f32,
    #[serde(default = "default_smudge_strength")]
    pub smudge_strength: f32,
    #[serde(default = "default_scatter_radius")]
    pub scatter_radius: u32,
    #[serde(default)]
    pub stabilizer: f32,
    #[serde(default)]
    pub pressure_size: bool,
    #[serde(default)]
    pub pressure_opacity: bool,
    #[serde(default)]
    pub rotate_stamp_to_stroke: bool,
}

impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            active_tool: ToolKind::Pencil,
            fg_color: [245, 244, 250, 255],
            bg_color: [20, 18, 29, 255],
            brush_size: 1,
            pixel_perfect: true,
            eraser_pixel_perfect: false,
            lock_alpha: false,
            symmetry: SymmetryMode::None,
            dither_pattern: DitherPattern::Checker50,
            filled_shape: false,
            wand_global: false,
            wrap_around: true,
            batch_mode: false,
            two_columns: true,
            custom_brush: None,
            click_outline_mode: false,
            gradient_kind: GradientKind::Linear,
            gradient_dither: GradientDither::None,
            tolerance: 0,
            selection_mode: SelectionMode::default(),
            spray_density: default_spray_density(),
            smudge_strength: default_smudge_strength(),
            scatter_radius: default_scatter_radius(),
            stabilizer: 0.0,
            pressure_size: false,
            pressure_opacity: false,
            rotate_stamp_to_stroke: false,
        }
    }
}

impl ToolSettings {
    pub fn swap_fg_bg(&mut self) {
        std::mem::swap(&mut self.fg_color, &mut self.bg_color);
    }

    pub fn effective_brush_size(&self) -> u32 {
        if self.active_tool.supports_brush_size() {
            self.brush_size
        } else {
            1
        }
    }

    pub fn is_pixel_perfect_for(&self, tool: ToolKind) -> bool {
        match tool {
            ToolKind::Eraser => self.eraser_pixel_perfect,
            _ => self.pixel_perfect,
        }
    }

    pub fn apply_preset(&mut self, preset: &ToolPreset) {
        self.active_tool = preset.tool;
        self.brush_size = preset.brush_size.clamp(1, 32);
        self.pixel_perfect = preset.pixel_perfect;
        self.spray_density = preset.spray_density.clamp(0.05, 1.0);
        self.smudge_strength = preset.smudge_strength.clamp(0.05, 1.0);
        self.scatter_radius = preset.scatter_radius.clamp(1, 24);
        self.stabilizer = preset.stabilizer.clamp(0.0, 0.92);
        self.dither_pattern = preset.dither_pattern;
        self.pressure_size = preset.pressure_size;
        self.pressure_opacity = preset.pressure_opacity;
        self.rotate_stamp_to_stroke = preset.rotate_stamp_to_stroke;
    }

    pub fn to_preset(&self, name: String) -> ToolPreset {
        ToolPreset {
            name,
            tool: self.active_tool,
            brush_size: self.brush_size,
            pixel_perfect: self.pixel_perfect,
            spray_density: self.spray_density,
            smudge_strength: self.smudge_strength,
            scatter_radius: self.scatter_radius,
            stabilizer: self.stabilizer,
            dither_pattern: self.dither_pattern,
            pressure_size: self.pressure_size,
            pressure_opacity: self.pressure_opacity,
            rotate_stamp_to_stroke: self.rotate_stamp_to_stroke,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_supports_brush_size_and_effective_size() {
        let mut settings = ToolSettings {
            brush_size: 14,
            active_tool: ToolKind::Pencil,
            ..Default::default()
        };

        assert!(ToolKind::Pencil.supports_brush_size());
        assert!(ToolKind::Eraser.supports_brush_size());
        assert!(ToolKind::DitherBrush.supports_brush_size());
        assert!(ToolKind::Shading.supports_brush_size());
        assert!(ToolKind::Spray.supports_brush_size());
        assert!(ToolKind::Smudge.supports_brush_size());
        assert!(ToolKind::Scatter.supports_brush_size());
        assert!(ToolKind::Line.supports_brush_size());
        assert!(ToolKind::Curve.supports_brush_size());
        assert!(ToolKind::Rectangle.supports_brush_size());
        assert!(ToolKind::Ellipse.supports_brush_size());

        assert_eq!(settings.effective_brush_size(), 14);

        settings.active_tool = ToolKind::Eyedropper;
        assert!(!ToolKind::Eyedropper.supports_brush_size());
        assert_eq!(settings.effective_brush_size(), 1);

        settings.active_tool = ToolKind::FloodFill;
        assert!(!ToolKind::FloodFill.supports_brush_size());
        assert_eq!(settings.effective_brush_size(), 1);

        settings.active_tool = ToolKind::MagicWand;
        assert!(!ToolKind::MagicWand.supports_brush_size());
        assert_eq!(settings.effective_brush_size(), 1);

        settings.active_tool = ToolKind::Lasso;
        assert!(!ToolKind::Lasso.supports_brush_size());
        assert_eq!(settings.effective_brush_size(), 1);

        settings.active_tool = ToolKind::RectSelect;
        assert!(!ToolKind::RectSelect.supports_brush_size());
        assert_eq!(settings.effective_brush_size(), 1);

        settings.active_tool = ToolKind::PivotPoint;
        assert!(!ToolKind::PivotPoint.supports_brush_size());
        assert_eq!(settings.effective_brush_size(), 1);

        settings.active_tool = ToolKind::Pencil;
        assert_eq!(settings.effective_brush_size(), 14);
    }

    #[test]
    fn test_pixel_perfect_defaults_per_tool() {
        let settings = ToolSettings::default();
        assert!(settings.is_pixel_perfect_for(ToolKind::Pencil));
        assert!(settings.is_pixel_perfect_for(ToolKind::Curve));
        assert!(!settings.is_pixel_perfect_for(ToolKind::Eraser));
    }

    #[test]
    fn test_tool_presets_roundtrip_and_apply() {
        let mut settings = ToolSettings::default();
        let builtins = ToolPreset::builtin_presets();
        assert!(builtins.len() >= 5);
        settings.apply_preset(&builtins[2]);
        assert_eq!(settings.active_tool, ToolKind::Spray);
        assert_eq!(settings.brush_size, 6);
        assert!(settings.pressure_opacity);

        let saved = settings.to_preset("My Custom Spray".to_string());
        let json = serde_json::to_string(&saved).expect("serialize preset");
        let parsed: ToolPreset = serde_json::from_str(&json).expect("deserialize preset");
        assert_eq!(parsed, saved);
    }

    #[test]
    fn test_builtin_tool_presets_have_i18n_keys_and_custom_fallback() {
        let i18n = crate::i18n::I18n::default();
        let builtins = ToolPreset::builtin_presets();
        assert_eq!(builtins.len(), 5);
        for preset in &builtins {
            let key = preset
                .builtin_i18n_key()
                .expect("built-in preset should map to an i18n key");
            assert_eq!(preset.display_name(&i18n), i18n.tr(key));
        }

        let custom = ToolSettings::default().to_preset("My Custom Pen".to_string());
        assert_eq!(custom.builtin_i18n_key(), None);
        assert_eq!(custom.display_name(&i18n), "My Custom Pen");
    }
}
