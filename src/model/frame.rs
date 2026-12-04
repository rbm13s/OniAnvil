use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActionPoint {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub color: [u8; 4],
}

impl Default for ActionPoint {
    fn default() -> Self {
        Self {
            name: String::from("action_point"),
            x: 0,
            y: 0,
            color: [0, 220, 255, 255],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PivotConfig {
    pub show_gizmos: bool,
    pub origin_x: i32,
    pub origin_y: i32,
    pub action_points: Vec<ActionPoint>,
}

impl Default for PivotConfig {
    fn default() -> Self {
        Self {
            show_gizmos: false,
            origin_x: 16,
            origin_y: 32,
            action_points: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Dodge,
    Burn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

impl BlendMode {
    pub const ALL: &'static [BlendMode] = &[
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::Darken,
        Self::Lighten,
        Self::Dodge,
        Self::Burn,
        Self::HardLight,
        Self::SoftLight,
        Self::Difference,
        Self::Exclusion,
        Self::Hue,
        Self::Saturation,
        Self::Color,
        Self::Luminosity,
    ];

    pub fn as_aseprite_id(self) -> u16 {
        match self {
            Self::Normal => 0,
            Self::Multiply => 1,
            Self::Screen => 2,
            Self::Overlay => 3,
            Self::Darken => 4,
            Self::Lighten => 5,
            Self::Dodge => 6,
            Self::Burn => 7,
            Self::HardLight => 8,
            Self::SoftLight => 9,
            Self::Difference => 10,
            Self::Exclusion => 11,
            Self::Hue => 12,
            Self::Saturation => 13,
            Self::Color => 14,
            Self::Luminosity => 15,
        }
    }

    pub fn from_aseprite_id(id: u16) -> Self {
        match id {
            0 => Self::Normal,
            1 => Self::Multiply,
            2 => Self::Screen,
            3 => Self::Overlay,
            4 => Self::Darken,
            5 => Self::Lighten,
            6 => Self::Dodge,
            7 => Self::Burn,
            8 => Self::HardLight,
            9 => Self::SoftLight,
            10 => Self::Difference,
            11 => Self::Exclusion,
            12 => Self::Hue,
            13 => Self::Saturation,
            14 => Self::Color,
            15 => Self::Luminosity,
            _ => Self::Normal,
        }
    }

    pub fn as_json_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Multiply => "multiply",
            Self::Screen => "screen",
            Self::Overlay => "overlay",
            Self::Darken => "darken",
            Self::Lighten => "lighten",
            Self::Dodge => "color_dodge",
            Self::Burn => "color_burn",
            Self::HardLight => "hard_light",
            Self::SoftLight => "soft_light",
            Self::Difference => "difference",
            Self::Exclusion => "exclusion",
            Self::Hue => "hsl_hue",
            Self::Saturation => "hsl_saturation",
            Self::Color => "hsl_color",
            Self::Luminosity => "hsl_luminosity",
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Normal => "blend.normal",
            Self::Multiply => "blend.multiply",
            Self::Screen => "blend.screen",
            Self::Overlay => "blend.overlay",
            Self::Darken => "blend.darken",
            Self::Lighten => "blend.lighten",
            Self::Dodge => "blend.dodge",
            Self::Burn => "blend.burn",
            Self::HardLight => "blend.hard_light",
            Self::SoftLight => "blend.soft_light",
            Self::Difference => "blend.difference",
            Self::Exclusion => "blend.exclusion",
            Self::Hue => "blend.hue",
            Self::Saturation => "blend.saturation",
            Self::Color => "blend.color",
            Self::Luminosity => "blend.luminosity",
        }
    }

    #[allow(dead_code)]
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Multiply => "Multiply",
            Self::Screen => "Screen",
            Self::Overlay => "Overlay",
            Self::Darken => "Darken",
            Self::Lighten => "Lighten",
            Self::Dodge => "Dodge",
            Self::Burn => "Burn",
            Self::HardLight => "Hard Light",
            Self::SoftLight => "Soft Light",
            Self::Difference => "Difference",
            Self::Exclusion => "Exclusion",
            Self::Hue => "Hue",
            Self::Saturation => "Saturation",
            Self::Color => "Color",
            Self::Luminosity => "Luminosity",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerMeta {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f32,
    #[serde(default)]
    pub blend_mode: BlendMode,
    #[serde(default)]
    pub clip_to_below: bool,
    #[serde(default)]
    pub is_group: bool,
    #[serde(default)]
    pub child_level: u16,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cel_opacities: Vec<f32>,
    #[serde(default)]
    pub embedded_base64: Option<String>,
    #[serde(skip)]
    pub layer_rgba: Option<image::RgbaImage>,
}

impl PartialEq for LayerMeta {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.visible == other.visible
            && self.locked == other.locked
            && (self.opacity - other.opacity).abs() < 1e-5
            && self.blend_mode == other.blend_mode
            && self.clip_to_below == other.clip_to_below
            && self.is_group == other.is_group
            && self.child_level == other.child_level
            && self.collapsed == other.collapsed
            && self.cel_opacities.len() == other.cel_opacities.len()
            && self
                .cel_opacities
                .iter()
                .zip(other.cel_opacities.iter())
                .all(|(a, b)| (a - b).abs() < 1e-5)
            && self.embedded_base64 == other.embedded_base64
    }
}

impl Default for LayerMeta {
    fn default() -> Self {
        Self {
            name: String::from("Layer 1"),
            visible: true,
            locked: false,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            clip_to_below: false,
            is_group: false,
            child_level: 0,
            collapsed: false,
            cel_opacities: Vec::new(),
            embedded_base64: None,
            layer_rgba: None,
        }
    }
}

impl LayerMeta {
    pub fn cel_opacity(&self, frame_idx: usize) -> f32 {
        self.cel_opacities
            .get(frame_idx)
            .copied()
            .unwrap_or(1.0)
            .clamp(0.0, 1.0)
    }

    pub fn set_cel_opacity(&mut self, frame_idx: usize, opacity: f32) {
        let v = opacity.clamp(0.0, 1.0);
        if frame_idx >= self.cel_opacities.len() {
            if (v - 1.0).abs() < 1e-4 {
                return;
            }
            self.cel_opacities.resize(frame_idx + 1, 1.0);
        }
        self.cel_opacities[frame_idx] = v;
        if self.cel_opacities.iter().all(|&o| (o - 1.0).abs() < 1e-4) {
            self.cel_opacities.clear();
        }
    }

    pub fn has_custom_cel_opacities(&self) -> bool {
        self.cel_opacities
            .iter()
            .any(|&o| (o - 1.0).abs() >= 1e-4)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ActionPointCoord {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FrameMeta {
    /// Duration multiplier in animation ticks (e.g., 1 = standard frame time, 3 = hold 3x ticks).
    pub hold_multiplier: u32,
    /// If Some(linked_index), this frame shares pixel content with frame `linked_index`.
    #[serde(default)]
    pub linked_from: Option<usize>,
    /// Per-frame coordinates for action points. Falls back to `PivotConfig::action_points` if not present.
    #[serde(default)]
    pub action_points: Vec<ActionPointCoord>,
    /// Whether this frame was generated via inbetween frame interpolation.
    #[serde(default)]
    pub is_generated: bool,
}

impl Default for FrameMeta {
    fn default() -> Self {
        Self {
            hold_multiplier: 1,
            linked_from: None,
            action_points: Vec::new(),
            is_generated: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TagDirection {
    #[default]
    #[serde(rename = "forward")]
    Forward,
    #[serde(rename = "reverse")]
    Reverse,
    #[serde(rename = "pingpong")]
    PingPong,
}

impl TagDirection {
    pub fn as_direction_str(self) -> &'static str {
        match self {
            Self::Forward => "forward",
            Self::Reverse => "reverse",
            Self::PingPong => "pingpong",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FrameTag {
    pub name: String,
    pub start_frame: usize,
    pub end_frame: usize,
    pub color: [u8; 4],
    #[serde(default)]
    pub direction: TagDirection,
}

impl Default for FrameTag {
    fn default() -> Self {
        Self {
            name: String::from("idle"),
            start_frame: 0,
            end_frame: 0,
            color: [110, 175, 235, 255],
            direction: TagDirection::Forward,
        }
    }
}
