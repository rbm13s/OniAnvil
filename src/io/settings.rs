use crate::canvas::viewport::BackgroundMode;
use crate::i18n::Language;
use crate::theme::AppTheme;
use serde::{Deserialize, Serialize};
use crate::tools::ToolPreset;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn default_tool_presets() -> Vec<ToolPreset> {
    ToolPreset::builtin_presets()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBinding {
    pub key: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
}

impl KeyBinding {
    pub fn new(key: &str, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key: key.to_string(),
            ctrl,
            shift,
            alt,
        }
    }

    pub fn unbound() -> Self {
        Self {
            key: String::new(),
            ctrl: false,
            shift: false,
            alt: false,
        }
    }

    pub fn is_unbound(&self) -> bool {
        self.key.is_empty()
    }

    pub fn from_egui(key: egui::Key, mods: egui::Modifiers) -> Self {
        Self {
            key: key.name().to_string(),
            ctrl: mods.ctrl || mods.command,
            shift: mods.shift,
            alt: mods.alt,
        }
    }

    pub fn to_egui_key(&self) -> Option<egui::Key> {
        if self.is_unbound() {
            return None;
        }
        egui::Key::from_name(&self.key)
    }

    pub fn to_egui_modifiers(&self) -> egui::Modifiers {
        egui::Modifiers {
            alt: self.alt,
            ctrl: self.ctrl,
            shift: self.shift,
            command: self.ctrl,
            mac_cmd: false,
        }
    }

    pub fn matches_modifiers(&self, mods: &egui::Modifiers) -> bool {
        let ctrl_down = mods.ctrl || mods.command;
        ctrl_down == self.ctrl && mods.shift == self.shift && mods.alt == self.alt
    }

    pub fn matches_input_with_physical(&self, input: &egui::InputState) -> bool {
        let Some(k) = self.to_egui_key() else {
            return false;
        };
        if input.key_pressed(k) && self.matches_modifiers(&input.modifiers) {
            return true;
        }
        input.events.iter().any(|e| match e {
            egui::Event::Key {
                key,
                physical_key,
                pressed: true,
                modifiers,
                ..
            } => (*key == k || *physical_key == Some(k)) && self.matches_modifiers(modifiers),
            _ => false,
        })
    }

    pub fn display_label(&self) -> String {
        if self.is_unbound() {
            return "—".to_string();
        }
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        parts.push(self.key.clone());
        parts.join("+")
    }
}

pub fn is_modifier_key(key: egui::Key) -> bool {
    let n = key.name();
    n.starts_with("Control")
        || n.starts_with("Shift")
        || n.starts_with("Alt")
        || n.starts_with("Super")
        || n.starts_with("Meta")
        || matches!(
            n,
            "Command" | "CapsLock" | "NumLock" | "ScrollLock" | "Fn" | "FnLock"
        )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HotkeyAction {
    NewProject,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    Undo,
    Redo,
    SelectAll,
    Deselect,
    Copy,
    Cut,
    Paste,
    FlipHorizontal,
    FlipVertical,
    ToggleGrid,
    ResetZoom,
    ZoomIn,
    ZoomOut,
    FocusMode,
    ToggleAnimation,
    PrevFrame,
    NextFrame,
    ToolPencil,
    ToolEraser,
    ToolFloodFill,
    ToolEyedropper,
    ToolLine,
    ToolRectangle,
    ToolEllipse,
    ToolRectSelect,
    ToolSpray,
    ToolSmudge,
    ToolScatter,
    SwapColors,
    BrushSmaller,
    BrushLarger,
}

impl HotkeyAction {
    pub const ALL: &'static [HotkeyAction] = &[
        HotkeyAction::NewProject,
        HotkeyAction::OpenProject,
        HotkeyAction::SaveProject,
        HotkeyAction::SaveProjectAs,
        HotkeyAction::Undo,
        HotkeyAction::Redo,
        HotkeyAction::SelectAll,
        HotkeyAction::Deselect,
        HotkeyAction::Copy,
        HotkeyAction::Cut,
        HotkeyAction::Paste,
        HotkeyAction::FlipHorizontal,
        HotkeyAction::FlipVertical,
        HotkeyAction::ToggleGrid,
        HotkeyAction::ResetZoom,
        HotkeyAction::ZoomIn,
        HotkeyAction::ZoomOut,
        HotkeyAction::FocusMode,
        HotkeyAction::ToggleAnimation,
        HotkeyAction::PrevFrame,
        HotkeyAction::NextFrame,
        HotkeyAction::ToolPencil,
        HotkeyAction::ToolEraser,
        HotkeyAction::ToolFloodFill,
        HotkeyAction::ToolEyedropper,
        HotkeyAction::ToolLine,
        HotkeyAction::ToolRectangle,
        HotkeyAction::ToolEllipse,
        HotkeyAction::ToolRectSelect,
        HotkeyAction::ToolSpray,
        HotkeyAction::ToolSmudge,
        HotkeyAction::ToolScatter,
        HotkeyAction::SwapColors,
        HotkeyAction::BrushSmaller,
        HotkeyAction::BrushLarger,
    ];

    pub fn id(self) -> &'static str {
        match self {
            HotkeyAction::NewProject => "new_project",
            HotkeyAction::OpenProject => "open_project",
            HotkeyAction::SaveProject => "save_project",
            HotkeyAction::SaveProjectAs => "save_project_as",
            HotkeyAction::Undo => "undo",
            HotkeyAction::Redo => "redo",
            HotkeyAction::SelectAll => "select_all",
            HotkeyAction::Deselect => "deselect",
            HotkeyAction::Copy => "copy",
            HotkeyAction::Cut => "cut",
            HotkeyAction::Paste => "paste",
            HotkeyAction::FlipHorizontal => "flip_horizontal",
            HotkeyAction::FlipVertical => "flip_vertical",
            HotkeyAction::ToggleGrid => "toggle_grid",
            HotkeyAction::ResetZoom => "reset_zoom",
            HotkeyAction::ZoomIn => "zoom_in",
            HotkeyAction::ZoomOut => "zoom_out",
            HotkeyAction::FocusMode => "focus_mode",
            HotkeyAction::ToggleAnimation => "toggle_animation",
            HotkeyAction::PrevFrame => "prev_frame",
            HotkeyAction::NextFrame => "next_frame",
            HotkeyAction::ToolPencil => "tool_pencil",
            HotkeyAction::ToolEraser => "tool_eraser",
            HotkeyAction::ToolFloodFill => "tool_flood_fill",
            HotkeyAction::ToolEyedropper => "tool_eyedropper",
            HotkeyAction::ToolLine => "tool_line",
            HotkeyAction::ToolRectangle => "tool_rectangle",
            HotkeyAction::ToolEllipse => "tool_ellipse",
            HotkeyAction::ToolRectSelect => "tool_rect_select",
            HotkeyAction::ToolSpray => "tool_spray",
            HotkeyAction::ToolSmudge => "tool_smudge",
            HotkeyAction::ToolScatter => "tool_scatter",
            HotkeyAction::SwapColors => "swap_colors",
            HotkeyAction::BrushSmaller => "brush_smaller",
            HotkeyAction::BrushLarger => "brush_larger",
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            HotkeyAction::NewProject => "menu.file.new",
            HotkeyAction::OpenProject => "menu.file.open",
            HotkeyAction::SaveProject => "menu.file.save",
            HotkeyAction::SaveProjectAs => "menu.file.save_as",
            HotkeyAction::Undo => "menu.edit.undo",
            HotkeyAction::Redo => "menu.edit.redo",
            HotkeyAction::SelectAll => "menu.edit.select_all",
            HotkeyAction::Deselect => "modal.hotkeys.deselect",
            HotkeyAction::Copy => "menu.edit.copy",
            HotkeyAction::Cut => "menu.edit.cut",
            HotkeyAction::Paste => "menu.edit.paste",
            HotkeyAction::FlipHorizontal => "menu.edit.flip_h",
            HotkeyAction::FlipVertical => "menu.edit.flip_v",
            HotkeyAction::ToggleGrid => "modal.hotkeys.toggle_grid",
            HotkeyAction::ResetZoom => "hotkeys.reset_zoom",
            HotkeyAction::ZoomIn => "hotkeys.zoom_in",
            HotkeyAction::ZoomOut => "hotkeys.zoom_out",
            HotkeyAction::FocusMode => "modal.hotkeys.toggle_docks",
            HotkeyAction::ToggleAnimation => "modal.hotkeys.play_pause",
            HotkeyAction::PrevFrame => "hotkeys.prev_frame",
            HotkeyAction::NextFrame => "hotkeys.next_frame",
            HotkeyAction::ToolPencil => "tools.pencil.title",
            HotkeyAction::ToolEraser => "tools.eraser.title",
            HotkeyAction::ToolFloodFill => "tools.fill.title",
            HotkeyAction::ToolEyedropper => "tools.eyedropper.title",
            HotkeyAction::ToolLine => "tools.line.title",
            HotkeyAction::ToolRectangle => "tools.rect.title",
            HotkeyAction::ToolEllipse => "tools.ellipse.title",
            HotkeyAction::ToolRectSelect => "tools.select_rect.title",
            HotkeyAction::ToolSpray => "tools.spray.title",
            HotkeyAction::ToolSmudge => "tools.smudge.title",
            HotkeyAction::ToolScatter => "tools.scatter.title",
            HotkeyAction::SwapColors => "modal.hotkeys.swap_colors",
            HotkeyAction::BrushSmaller => "hotkeys.brush_smaller",
            HotkeyAction::BrushLarger => "hotkeys.brush_larger",
        }
    }

    pub fn default_binding(self) -> KeyBinding {
        match self {
            HotkeyAction::NewProject => KeyBinding::new("N", true, false, false),
            HotkeyAction::OpenProject => KeyBinding::new("O", true, false, false),
            HotkeyAction::SaveProject => KeyBinding::new("S", true, false, false),
            HotkeyAction::SaveProjectAs => KeyBinding::new("S", true, true, false),
            HotkeyAction::Undo => KeyBinding::new("Z", true, false, false),
            HotkeyAction::Redo => KeyBinding::new("Y", true, false, false),
            HotkeyAction::SelectAll => KeyBinding::new("A", true, false, false),
            HotkeyAction::Deselect => KeyBinding::new("D", true, false, false),
            HotkeyAction::Copy => KeyBinding::new("C", true, false, false),
            HotkeyAction::Cut => KeyBinding::new("X", true, false, false),
            HotkeyAction::Paste => KeyBinding::new("V", true, false, false),
            HotkeyAction::FlipHorizontal => KeyBinding::new("H", false, true, false),
            HotkeyAction::FlipVertical => KeyBinding::new("V", false, true, false),
            HotkeyAction::ToggleGrid => KeyBinding::new("G", true, false, false),
            HotkeyAction::ResetZoom => KeyBinding::new("0", true, false, false),
            HotkeyAction::ZoomIn => KeyBinding::new("=", true, false, false),
            HotkeyAction::ZoomOut => KeyBinding::new("-", true, false, false),
            HotkeyAction::FocusMode => KeyBinding::new("Tab", false, false, false),
            HotkeyAction::ToggleAnimation => KeyBinding::new("Enter", false, false, false),
            HotkeyAction::PrevFrame => KeyBinding::new(",", false, false, false),
            HotkeyAction::NextFrame => KeyBinding::new(".", false, false, false),
            HotkeyAction::ToolPencil => KeyBinding::new("B", false, false, false),
            HotkeyAction::ToolEraser => KeyBinding::new("E", false, false, false),
            HotkeyAction::ToolFloodFill => KeyBinding::new("G", false, false, false),
            HotkeyAction::ToolEyedropper => KeyBinding::new("I", false, false, false),
            HotkeyAction::ToolLine => KeyBinding::new("L", false, false, false),
            HotkeyAction::ToolRectangle => KeyBinding::new("U", false, false, false),
            HotkeyAction::ToolEllipse => KeyBinding::new("O", false, false, false),
            HotkeyAction::ToolRectSelect => KeyBinding::new("M", false, false, false),
            HotkeyAction::ToolSpray => KeyBinding::new("Y", false, false, false),
            HotkeyAction::ToolSmudge => KeyBinding::new("K", false, false, false),
            HotkeyAction::ToolScatter => KeyBinding::new("J", false, false, false),
            HotkeyAction::SwapColors => KeyBinding::new("X", false, false, false),
            HotkeyAction::BrushSmaller => KeyBinding::new("[", false, false, false),
            HotkeyAction::BrushLarger => KeyBinding::new("]", false, false, false),
        }
    }
}

fn default_tools_two_columns() -> bool {
    true
}

fn default_custom_bg_color() -> [u8; 4] {
    [56, 62, 74, 255]
}

pub fn default_recent_colors() -> Vec<[u8; 4]> {
    vec![
        [0, 0, 0, 255],       // Black
        [255, 255, 255, 255], // White
        [128, 128, 128, 255], // Gray
        [230, 41, 55, 255],   // Red
        [255, 161, 0, 255],   // Orange
        [253, 249, 0, 255],   // Yellow
        [0, 228, 48, 255],    // Green
        [0, 180, 240, 255],   // Cyan
        [0, 121, 241, 255],   // Blue
        [153, 51, 238, 255],  // Purple
    ]
}

fn default_new_project_is_atlas() -> bool {
    true
}
fn default_new_project_frame_dim() -> u32 {
    48
}
fn default_new_project_frame_count() -> u32 {
    4
}
fn default_new_project_columns() -> u32 {
    4
}
fn default_new_project_limit_index() -> usize {
    2
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewProjectDefaults {
    #[serde(default = "default_new_project_is_atlas")]
    pub is_animation_atlas: bool,
    #[serde(default = "default_new_project_frame_dim")]
    pub frame_width: u32,
    #[serde(default = "default_new_project_frame_dim")]
    pub frame_height: u32,
    #[serde(default = "default_new_project_frame_count")]
    pub frame_count: u32,
    #[serde(default = "default_new_project_columns")]
    pub columns: u32,
    #[serde(default)]
    pub selected_palette_preset: usize,
    #[serde(default = "default_new_project_limit_index")]
    pub color_limit_index: usize,
}

impl Default for NewProjectDefaults {
    fn default() -> Self {
        Self {
            is_animation_atlas: default_new_project_is_atlas(),
            frame_width: default_new_project_frame_dim(),
            frame_height: default_new_project_frame_dim(),
            frame_count: default_new_project_frame_count(),
            columns: default_new_project_columns(),
            selected_palette_preset: 0,
            color_limit_index: default_new_project_limit_index(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub theme: AppTheme,
    #[serde(default = "default_tools_two_columns")]
    pub tools_two_columns: bool,
    #[serde(default)]
    pub recent_projects: Vec<PathBuf>,
    #[serde(default = "default_recent_colors")]
    pub recent_colors: Vec<[u8; 4]>,
    #[serde(default)]
    pub new_project: NewProjectDefaults,
    #[serde(default)]
    pub background_mode: BackgroundMode,
    #[serde(default = "default_custom_bg_color")]
    pub custom_bg_color: [u8; 4],
    #[serde(default)]
    pub custom_hotkeys: HashMap<String, KeyBinding>,
    #[serde(default = "default_tool_presets")]
    pub tool_presets: Vec<ToolPreset>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::detect_system_or_en(),
            theme: AppTheme::StudioDark,
            tools_two_columns: true,
            recent_projects: Vec::new(),
            recent_colors: default_recent_colors(),
            new_project: NewProjectDefaults::default(),
            background_mode: BackgroundMode::DarkCheckerboard,
            custom_bg_color: default_custom_bg_color(),
            custom_hotkeys: HashMap::new(),
            tool_presets: default_tool_presets(),
        }
    }
}

impl AppSettings {
    pub fn binding_for(&self, action: HotkeyAction) -> KeyBinding {
        self.custom_hotkeys
            .get(action.id())
            .cloned()
            .unwrap_or_else(|| action.default_binding())
    }

    pub fn set_hotkey(&mut self, action: HotkeyAction, binding: KeyBinding) {
        if binding == action.default_binding() {
            self.custom_hotkeys.remove(action.id());
        } else {
            self.custom_hotkeys.insert(action.id().to_string(), binding);
        }
    }

    pub fn is_customized(&self, action: HotkeyAction) -> bool {
        self.custom_hotkeys.contains_key(action.id())
    }

    pub fn set_hotkey_unique(
        &mut self,
        action: HotkeyAction,
        binding: KeyBinding,
    ) -> Vec<HotkeyAction> {
        let mut conflicts = Vec::new();
        if !binding.is_unbound() {
            for &other in HotkeyAction::ALL {
                if other != action && self.binding_for(other) == binding {
                    self.custom_hotkeys
                        .insert(other.id().to_string(), KeyBinding::unbound());
                    conflicts.push(other);
                }
            }
        }
        self.set_hotkey(action, binding);
        conflicts
    }

    pub fn reset_hotkey(&mut self, action: HotkeyAction) -> Vec<HotkeyAction> {
        self.set_hotkey_unique(action, action.default_binding())
    }

    pub fn reset_all_hotkeys(&mut self) {
        self.custom_hotkeys.clear();
    }
    pub fn settings_file_path() -> PathBuf {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                return PathBuf::from(appdata)
                    .join("OniAnvil")
                    .join("settings.json");
            }
            if let Ok(userprofile) = std::env::var("USERPROFILE") {
                return PathBuf::from(userprofile)
                    .join("AppData")
                    .join("Roaming")
                    .join("OniAnvil")
                    .join("settings.json");
            }
            #[cfg(target_os = "macos")]
            if let Ok(home) = std::env::var("HOME") {
                return PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("OniAnvil")
                    .join("settings.json");
            }
            if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
                if !xdg_config.trim().is_empty() {
                    return PathBuf::from(xdg_config)
                        .join("OniAnvil")
                        .join("settings.json");
                }
            }
            if let Ok(home) = std::env::var("HOME") {
                return PathBuf::from(home)
                    .join(".config")
                    .join("OniAnvil")
                    .join("settings.json");
            }
        }
        PathBuf::from("onianvil_settings.json")
    }

    #[allow(dead_code)]
    pub fn file_path() -> PathBuf {
        Self::settings_file_path()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn save_web_cookie(json: &str) {
        use base64::Engine as _;
        use wasm_bindgen::JsCast as _;
        if let Some(window) = web_sys::window() {
            if let Some(doc) = window.document() {
                if let Ok(html_doc) = doc.dyn_into::<web_sys::HtmlDocument>() {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(json);
                    let cookie = format!(
                        "onianvil_settings={}; max-age=31536000; path=/; SameSite=Lax",
                        encoded
                    );
                    let _ = html_doc.set_cookie(&cookie);
                }
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn load_web_cookie() -> Option<String> {
        use base64::Engine as _;
        use wasm_bindgen::JsCast as _;
        if let Some(window) = web_sys::window() {
            if let Some(doc) = window.document() {
                if let Ok(html_doc) = doc.dyn_into::<web_sys::HtmlDocument>() {
                    if let Ok(cookies) = html_doc.cookie() {
                        for item in cookies.split(';') {
                            let mut parts = item.trim().splitn(2, '=');
                            if let (Some(k), Some(v)) = (parts.next(), parts.next()) {
                                if k == "onianvil_settings" {
                                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(v) {
                                        if let Ok(s) = String::from_utf8(bytes) {
                                            return Some(s);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn sanitize_loaded(&mut self) {
        self.recent_projects.truncate(10);
        if self.recent_colors.is_empty() {
            self.recent_colors = default_recent_colors();
        }
        self.recent_colors.truncate(10);

        self.custom_hotkeys.retain(|_, binding| {
            binding.is_unbound() || binding.to_egui_key().is_some_and(|k| !is_modifier_key(k))
        });

        let mut used: Vec<KeyBinding> = Vec::new();
        for &action in HotkeyAction::ALL {
            let b = self.binding_for(action);
            if b.is_unbound() {
                continue;
            }
            if used.contains(&b) {
                self.custom_hotkeys
                    .insert(action.id().to_string(), KeyBinding::unbound());
            } else {
                used.push(b);
            }
        }
    }

    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = storage;
            let path = Self::settings_file_path();
            if !path.exists() {
                let def = Self::default();
                let _ = def.save();
                return def;
            }
            match std::fs::read_to_string(&path) {
                Ok(txt) => match serde_json::from_str::<Self>(&txt) {
                    Ok(mut cfg) => {
                        cfg.sanitize_loaded();
                        cfg
                    }
                    Err(_) => {
                        let bak = path.with_extension("json.corrupt.bak");
                        let _ = std::fs::copy(&path, &bak);
                        Self::default()
                    }
                },
                Err(_) => Self::default(),
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(storage) = storage {
                if let Some(json) = storage.get_string("onianvil_settings") {
                    if let Ok(mut cfg) = serde_json::from_str::<Self>(&json) {
                        cfg.sanitize_loaded();
                        return cfg;
                    }
                }
            }
            if let Some(json) = Self::load_web_cookie() {
                if let Ok(mut cfg) = serde_json::from_str::<Self>(&json) {
                    cfg.sanitize_loaded();
                    return cfg;
                }
            }
            Self::default()
        }
    }

    pub fn save(&self) -> Result<PathBuf, String> {
        if cfg!(test) {
            return Ok(PathBuf::new());
        }
        let path = Self::settings_file_path();
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let json = serde_json::to_string_pretty(self)
                .map_err(|e| format!("Failed to serialize settings: {}", e))?;
            fn write_settings_atomic_native(path: &Path, json: &str) -> Result<(), String> {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let tmp_path = path.with_extension("json.tmp");
                let write_res = (|| -> std::io::Result<()> {
                    use std::io::Write as _;
                    let mut f = std::fs::File::create(&tmp_path)?;
                    f.write_all(json.as_bytes())?;
                    f.sync_all()
                })();
                if let Err(e) = write_res {
                    let _ = std::fs::remove_file(&tmp_path);
                    return Err(format!(
                        "Failed to write settings to {}: {}",
                        tmp_path.display(),
                        e
                    ));
                }
                if let Err(e) = std::fs::rename(&tmp_path, path) {
                    let _ = std::fs::remove_file(&tmp_path);
                    return Err(format!(
                        "Failed to write settings to {}: {}",
                        path.display(),
                        e
                    ));
                }
                Ok(())
            }

            static SETTINGS_WRITER: std::sync::OnceLock<
                std::sync::mpsc::Sender<(PathBuf, String)>,
            > = std::sync::OnceLock::new();
            let tx = SETTINGS_WRITER.get_or_init(|| {
                let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, String)>();
                let _ = std::thread::Builder::new()
                    .name("onianvil_settings_writer".into())
                    .spawn(move || {
                        while let Ok((mut target_path, mut latest_json)) = rx.recv() {
                            while let Ok((next_path, next_json)) = rx.try_recv() {
                                target_path = next_path;
                                latest_json = next_json;
                            }
                            let _ = write_settings_atomic_native(&target_path, &latest_json);
                        }
                    });
                tx
            });
            if let Err(std::sync::mpsc::SendError((p, j))) = tx.send((path.clone(), json)) {
                write_settings_atomic_native(&p, &j)?;
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(json) = serde_json::to_string(self) {
                Self::save_web_cookie(&json);
            }
        }

        Ok(path)
    }

    pub fn add_recent(&mut self, path: PathBuf) {
        self.recent_projects.retain(|p| p != &path);
        self.recent_projects.insert(0, path);
        self.recent_projects.truncate(10);
        let _ = self.save();
    }

    pub fn clear_recents(&mut self) {
        self.recent_projects.clear();
        let _ = self.save();
    }

    pub fn remove_recent(&mut self, path: &Path) {
        self.recent_projects.retain(|p| p != path);
        let _ = self.save();
    }

    pub fn add_recent_color(&mut self, color: [u8; 4]) {
        self.recent_colors.retain(|c| c != &color);
        self.recent_colors.insert(0, color);
        self.recent_colors.truncate(10);
        let _ = self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_settings_recent_projects_cap_and_order() {
        let mut settings = AppSettings::default();
        for i in 1..=15 {
            let p = PathBuf::from(format!("project_{}.onianvil.json", i));
            settings.recent_projects.retain(|item| item != &p);
            settings.recent_projects.insert(0, p);
            settings.recent_projects.truncate(10);
        }
        assert_eq!(settings.recent_projects.len(), 10);
        assert_eq!(
            settings.recent_projects[0],
            PathBuf::from("project_15.onianvil.json")
        );
        assert_eq!(
            settings.recent_projects[9],
            PathBuf::from("project_6.onianvil.json")
        );
    }

    #[test]
    fn test_app_settings_recent_colors_cap_and_order() {
        let mut settings = AppSettings::default();
        for i in 0..15 {
            settings.add_recent_color([i as u8, 10, 20, 255]);
        }
        assert_eq!(settings.recent_colors.len(), 10);
        assert_eq!(settings.recent_colors[0], [14, 10, 20, 255]);
        assert_eq!(settings.recent_colors[9], [5, 10, 20, 255]);

        // Re-adding existing color bumps it to front
        settings.add_recent_color([5, 10, 20, 255]);
        assert_eq!(settings.recent_colors[0], [5, 10, 20, 255]);
        assert_eq!(settings.recent_colors.len(), 10);
    }

    #[test]
    fn test_app_settings_clear_recents() {
        let mut settings = AppSettings::default();
        settings.recent_projects.push(PathBuf::from("proj1.png"));
        settings.recent_projects.push(PathBuf::from("proj2.png"));
        assert_eq!(settings.recent_projects.len(), 2);
        settings.clear_recents();
        assert!(settings.recent_projects.is_empty());
    }

    #[test]
    fn test_app_settings_json_roundtrip() {
        let original = AppSettings {
            language: Language::Russian,
            theme: AppTheme::CyberpunkNeon,
            tools_two_columns: false,
            recent_projects: vec![PathBuf::from("hero.png")],
            recent_colors: vec![[10, 20, 30, 255]],
            new_project: NewProjectDefaults {
                is_animation_atlas: false,
                frame_width: 256,
                frame_height: 256,
                frame_count: 1,
                columns: 1,
                selected_palette_preset: 3,
                color_limit_index: 1,
            },
            background_mode: BackgroundMode::SolidGreen,
            custom_bg_color: [20, 40, 60, 255],
            ..Default::default()
        };
        let json = serde_json::to_string(&original).unwrap();
        let loaded: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.language, Language::Russian);
        assert_eq!(loaded.theme, AppTheme::CyberpunkNeon);
        assert!(!loaded.tools_two_columns);
        assert_eq!(loaded.recent_projects.len(), 1);
        assert_eq!(loaded.recent_colors, vec![[10, 20, 30, 255]]);
        assert_eq!(loaded.new_project, original.new_project);
        assert_eq!(loaded.background_mode, BackgroundMode::SolidGreen);
        assert_eq!(loaded.custom_bg_color, [20, 40, 60, 255]);
        let legacy_loaded: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy_loaded.background_mode, BackgroundMode::DarkCheckerboard);
        assert_eq!(legacy_loaded.custom_bg_color, [56, 62, 74, 255]);
    }

    #[test]
    fn test_hotkey_binding_matching_and_settings_roundtrip() {
        let mut settings = AppSettings::default();
        for &action in HotkeyAction::ALL {
            assert!(
                action.default_binding().to_egui_key().is_some(),
                "invalid default key for {:?}",
                action
            );
        }
        assert_eq!(
            settings.binding_for(HotkeyAction::ToolSpray),
            KeyBinding::new("Y", false, false, false)
        );
        settings.set_hotkey(
            HotkeyAction::ToolSpray,
            KeyBinding::new("R", true, true, false),
        );
        let custom = settings.binding_for(HotkeyAction::ToolSpray);
        assert_eq!(custom.display_label(), "Ctrl+Shift+R");

        let json = serde_json::to_string(&settings).unwrap();
        let reloaded: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(
            reloaded.binding_for(HotkeyAction::ToolSpray),
            KeyBinding::new("R", true, true, false)
        );
        assert_eq!(reloaded.tool_presets.len(), ToolPreset::builtin_presets().len());

        // Default hotkeys must all be unique and non-modifier
        let defaults = AppSettings::default();
        let mut seen = std::collections::HashSet::new();
        for &action in HotkeyAction::ALL {
            let b = defaults.binding_for(action);
            let k = b.to_egui_key().unwrap();
            assert!(!is_modifier_key(k));
            assert!(
                seen.insert((b.key.clone(), b.ctrl, b.shift, b.alt)),
                "duplicate default hotkey: {:?} -> {}",
                action,
                b.display_label()
            );
        }

        // Rebinding to an already-taken shortcut unbinds the conflicting action cleanly
        let mut s2 = AppSettings::default();
        let conflicts = s2.set_hotkey_unique(
            HotkeyAction::ToolSpray,
            KeyBinding::new("B", false, false, false),
        );
        assert_eq!(conflicts, vec![HotkeyAction::ToolPencil]);
        assert!(s2.binding_for(HotkeyAction::ToolPencil).is_unbound());
        assert_eq!(s2.binding_for(HotkeyAction::ToolPencil).display_label(), "—");
        assert!(s2.is_customized(HotkeyAction::ToolSpray));
        assert!(s2.is_customized(HotkeyAction::ToolPencil));
    }

    #[test]
    fn test_sanitize_loaded_strips_invalid_modifier_keys_and_resolves_duplicates() {
        let mut settings = AppSettings::default();
        settings.custom_hotkeys.insert(
            HotkeyAction::ToolSpray.id().to_string(),
            KeyBinding::new("NotARealKey", false, false, false),
        );
        settings.custom_hotkeys.insert(
            HotkeyAction::ToolSmudge.id().to_string(),
            KeyBinding::new("ControlLeft", true, false, false),
        );
        settings.custom_hotkeys.insert(
            HotkeyAction::ToolScatter.id().to_string(),
            HotkeyAction::ToolPencil.default_binding(),
        );
        settings.sanitize_loaded();

        assert_eq!(
            settings.binding_for(HotkeyAction::ToolSpray),
            HotkeyAction::ToolSpray.default_binding()
        );
        assert_eq!(
            settings.binding_for(HotkeyAction::ToolSmudge),
            HotkeyAction::ToolSmudge.default_binding()
        );
        assert!(settings.binding_for(HotkeyAction::ToolScatter).is_unbound());
    }
}
