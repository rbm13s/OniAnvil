use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaletteSwap {
    pub name: String,
    pub colors: Vec<[u8; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaletteData {
    pub colors: Vec<[u8; 4]>,
    pub swaps: Vec<PaletteSwap>,
    pub active_swap_index: usize,
    pub global_color_replace: bool,
}

impl Default for PaletteData {
    fn default() -> Self {
        let default_colors = vec![
            [20, 18, 29, 255],
            [48, 44, 66, 255],
            [87, 82, 107, 255],
            [140, 135, 162, 255],
            [203, 200, 218, 255],
            [245, 244, 250, 255],
            [189, 55, 68, 255],
            [230, 108, 76, 255],
            [245, 185, 86, 255],
            [140, 199, 88, 255],
            [62, 150, 108, 255],
            [52, 118, 168, 255],
            [88, 166, 224, 255],
            [132, 92, 179, 255],
            [196, 112, 174, 255],
            [148, 95, 71, 255],
        ];
        Self {
            colors: default_colors.clone(),
            swaps: vec![PaletteSwap {
                name: String::from("Default"),
                colors: default_colors,
            }],
            active_swap_index: 0,
            global_color_replace: true,
        }
    }
}

/// Parses either a plain-text `.hex` file or a JASC-PAL `.pal` file into RGBA color slots.
pub fn parse_palette_text(content: &str) -> Vec<[u8; 4]> {
    let mut colors = Vec::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty()
            || line.starts_with(';')
            || line.starts_with("//")
            || line.eq_ignore_ascii_case("JASC-PAL")
            || line == "0100"
        {
            continue;
        }

        // Check if line is space-separated R G B (JASC-PAL)
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                parts[0].parse::<u8>(),
                parts[1].parse::<u8>(),
                parts[2].parse::<u8>(),
            ) {
                colors.push([r, g, b, 255]);
                continue;
            }
        }

        // Otherwise try parsing hex string (#RRGGBB or RRGGBB or RRGGBBAA)
        let hex = line.trim_start_matches('#');
        if hex.is_ascii() {
            if hex.len() == 6 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                ) {
                    colors.push([r, g, b, 255]);
                }
            } else if hex.len() == 8 {
                if let (Ok(r), Ok(g), Ok(b), Ok(a)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                    u8::from_str_radix(&hex[6..8], 16),
                ) {
                    colors.push([r, g, b, a]);
                }
            }
        }
    }
    colors
}

/// Formats palette colors into a clean `.hex` string (one `RRGGBB` per line).
pub fn format_palette_hex(colors: &[[u8; 4]]) -> String {
    let mut out = String::new();
    for &[r, g, b, _] in colors {
        out.push_str(&format!("{:02x}{:02x}{:02x}\n", r, g, b));
    }
    out
}

/// Formats palette colors into standard GIMP `.gpl` format.
pub fn format_palette_gpl(palette_name: &str, colors: &[[u8; 4]]) -> String {
    let mut out = String::from("GIMP Palette\n");
    out.push_str(&format!("Name: {}\n", palette_name));
    out.push_str("Columns: 8\n#\n");
    for (i, &[r, g, b, _]) in colors.iter().enumerate() {
        out.push_str(&format!("{:3} {:3} {:3}\tColor {}\n", r, g, b, i + 1));
    }
    out
}

/// Encodes palette colors into the binary Adobe Color Table (`.act`) format.
pub fn format_palette_act(colors: &[[u8; 4]]) -> Vec<u8> {
    let count = colors.len().min(256);
    let mut bytes = Vec::with_capacity(772);
    for col in colors.iter().take(256) {
        bytes.extend_from_slice(&[col[0], col[1], col[2]]);
    }
    bytes.resize(768, 0);
    if count < 256 {
        bytes.extend_from_slice(&(count as u16).to_be_bytes());
        bytes.extend_from_slice(&[0xFF, 0xFF]);
    }
    bytes
}

/// Curated two-point pixel-art gradient presets `(name_key, start_rgba, end_rgba)`.
pub const GRADIENT_PRESETS: &[(&str, [u8; 4], [u8; 4])] = &[
    ("gradient.preset.gold", [255, 244, 150, 255], [176, 94, 18, 255]),
    ("gradient.preset.steel", [228, 238, 248, 255], [64, 78, 98, 255]),
    ("gradient.preset.fire", [255, 245, 130, 255], [190, 34, 24, 255]),
    ("gradient.preset.ice", [235, 252, 255, 255], [46, 126, 214, 255]),
    ("gradient.preset.blood", [242, 68, 76, 255], [76, 10, 20, 255]),
    ("gradient.preset.emerald", [176, 248, 120, 255], [22, 112, 68, 255]),
    ("gradient.preset.arcane", [238, 168, 255, 255], [78, 36, 168, 255]),
    ("gradient.preset.twilight", [255, 166, 130, 255], [56, 36, 108, 255]),
    ("gradient.preset.stone", [198, 202, 204, 255], [76, 78, 86, 255]),
    ("gradient.preset.copper", [245, 178, 128, 255], [96, 48, 38, 255]),
    ("gradient.preset.poison", [204, 255, 84, 255], [62, 122, 24, 255]),
    ("gradient.preset.plasma", [255, 132, 224, 255], [68, 188, 245, 255]),
];

/// Algorithms for extracting a representative palette from an image or sprite sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PaletteExtractAlgorithm {
    /// Top most frequent colors across the image (default)
    #[default]
    MostFrequent,
    /// Median Cut color quantization (balanced representation of the color space)
    MedianCut,
    /// Perceptual diversity (maximizes minimum color distance to preserve accents)
    PerceptualDiversity,
    /// First appearance in raster order (natural scanline order)
    FirstAppearance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorOccurrence {
    pub color: [u8; 4],
    pub count: u32,
    pub first_index: usize,
}

/// Computes occurrences of every non-transparent unique color in `img`.
pub fn extract_color_occurrences(
    img: &RgbaImage,
    ignore_transparent: bool,
) -> Vec<ColorOccurrence> {
    use std::collections::HashMap;
    let mut map: HashMap<[u8; 4], (u32, usize)> = HashMap::new();
    let mut index = 0;

    for p in img.pixels() {
        if ignore_transparent && p[3] == 0 {
            index += 1;
            continue;
        }
        let rgba = if ignore_transparent {
            [p[0], p[1], p[2], 255]
        } else {
            p.0
        };
        let entry = map.entry(rgba).or_insert((0, index));
        entry.0 += 1;
        index += 1;
    }

    let mut result: Vec<ColorOccurrence> = map
        .into_iter()
        .map(|(color, (count, first_index))| ColorOccurrence {
            color,
            count,
            first_index,
        })
        .collect();

    // Default sort by frequency descending
    result.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.first_index.cmp(&b.first_index)));
    result
}

pub fn extract_by_frequency(
    occurrences: &[ColorOccurrence],
    limit: usize,
) -> Vec<[u8; 4]> {
    let mut sorted = occurrences.to_vec();
    sorted.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.first_index.cmp(&b.first_index)));
    sorted.into_iter().take(limit).map(|o| o.color).collect()
}

pub fn extract_by_appearance(
    occurrences: &[ColorOccurrence],
    limit: usize,
) -> Vec<[u8; 4]> {
    let mut sorted = occurrences.to_vec();
    sorted.sort_by_key(|o| o.first_index);
    sorted.into_iter().take(limit).map(|o| o.color).collect()
}

#[derive(Clone)]
struct MedianCutBox {
    colors: Vec<ColorOccurrence>,
    total_count: u64,
}

impl MedianCutBox {
    fn new(colors: Vec<ColorOccurrence>) -> Self {
        let total_count = colors.iter().map(|c| c.count as u64).sum();
        Self { colors, total_count }
    }

    fn channel_range(&self) -> (usize, u8) {
        let mut r_min = 255; let mut r_max = 0;
        let mut g_min = 255; let mut g_max = 0;
        let mut b_min = 255; let mut b_max = 0;
        for c in &self.colors {
            r_min = r_min.min(c.color[0]);
            r_max = r_max.max(c.color[0]);
            g_min = g_min.min(c.color[1]);
            g_max = g_max.max(c.color[1]);
            b_min = b_min.min(c.color[2]);
            b_max = b_max.max(c.color[2]);
        }
        let r_range = r_max.saturating_sub(r_min);
        let g_range = g_max.saturating_sub(g_min);
        let b_range = b_max.saturating_sub(b_min);
        let max_range = r_range.max(g_range).max(b_range);
        let channel = if max_range == r_range {
            0
        } else if max_range == g_range {
            1
        } else {
            2
        };
        (channel, max_range)
    }

    fn representative_color(&self) -> [u8; 4] {
        if self.colors.is_empty() {
            return [0, 0, 0, 255];
        }
        if self.colors.len() == 1 {
            return self.colors[0].color;
        }
        let mut sum_r = 0u64;
        let mut sum_g = 0u64;
        let mut sum_b = 0u64;
        for c in &self.colors {
            let cnt = c.count as u64;
            sum_r += c.color[0] as u64 * cnt;
            sum_g += c.color[1] as u64 * cnt;
            sum_b += c.color[2] as u64 * cnt;
        }
        let div = self.total_count.max(1);
        let target_r = (sum_r / div) as i32;
        let target_g = (sum_g / div) as i32;
        let target_b = (sum_b / div) as i32;

        let mut closest = self.colors[0].color;
        let mut min_d = i32::MAX;
        for c in &self.colors {
            let dr = c.color[0] as i32 - target_r;
            let dg = c.color[1] as i32 - target_g;
            let db = c.color[2] as i32 - target_b;
            let d = dr * dr + dg * dg + db * db;
            if d < min_d {
                min_d = d;
                closest = c.color;
            }
        }
        closest
    }

    fn split(mut self) -> (MedianCutBox, Option<MedianCutBox>) {
        if self.colors.len() <= 1 {
            return (self, None);
        }
        let (channel, max_range) = self.channel_range();
        if max_range == 0 {
            return (self, None);
        }

        self.colors.sort_by_key(|c| c.color[channel]);

        let half_count = self.total_count / 2;
        let mut running = 0u64;
        let mut split_idx = 1;
        for (i, c) in self.colors.iter().enumerate() {
            running += c.count as u64;
            if running >= half_count && i > 0 && i < self.colors.len() {
                split_idx = i;
                break;
            }
        }
        if split_idx >= self.colors.len() {
            split_idx = self.colors.len() / 2;
        }

        let right_colors = self.colors.split_off(split_idx);
        let left_box = MedianCutBox::new(self.colors);
        let right_box = MedianCutBox::new(right_colors);
        (left_box, Some(right_box))
    }
}

pub fn extract_by_median_cut(
    occurrences: &[ColorOccurrence],
    limit: usize,
) -> Vec<[u8; 4]> {
    if occurrences.is_empty() || limit == 0 {
        return Vec::new();
    }
    if occurrences.len() <= limit {
        return occurrences.iter().map(|o| o.color).collect();
    }

    let mut boxes = vec![MedianCutBox::new(occurrences.to_vec())];

    while boxes.len() < limit {
        // Pick the box with largest channel range that can be split
        let mut best_box_idx = None;
        let mut best_range = 0u8;

        for (i, b) in boxes.iter().enumerate() {
            if b.colors.len() > 1 {
                let (_, range) = b.channel_range();
                if range > best_range {
                    best_range = range;
                    best_box_idx = Some(i);
                }
            }
        }

        let idx = match best_box_idx {
            Some(i) => i,
            None => break, // No more boxes can be split
        };

        let target_box = boxes.swap_remove(idx);
        let (left, right) = target_box.split();
        boxes.push(left);
        if let Some(r) = right {
            boxes.push(r);
        }
    }

    // Sort boxes by total count descending so main clusters come first
    boxes.sort_by_key(|a| std::cmp::Reverse(a.total_count));
    let mut result = Vec::with_capacity(boxes.len());
    for b in boxes {
        let col = b.representative_color();
        if !result.contains(&col) {
            result.push(col);
        }
    }
    result
}

pub fn extract_by_diversity(
    occurrences: &[ColorOccurrence],
    limit: usize,
) -> Vec<[u8; 4]> {
    if occurrences.is_empty() || limit == 0 {
        return Vec::new();
    }
    if occurrences.len() <= limit {
        return occurrences.iter().map(|o| o.color).collect();
    }

    #[inline]
    fn color_dist_sq(c1: [u8; 4], c2: [u8; 4]) -> u32 {
        let dr = c1[0] as i32 - c2[0] as i32;
        let dg = c1[1] as i32 - c2[1] as i32;
        let db = c1[2] as i32 - c2[2] as i32;
        (2 * dr * dr + 4 * dg * dg + 3 * db * db) as u32
    }

    let mut selected = Vec::with_capacity(limit);
    selected.push(occurrences[0].color);

    let mut min_dists: Vec<u32> = occurrences
        .iter()
        .map(|o| color_dist_sq(o.color, selected[0]))
        .collect();

    while selected.len() < limit {
        let mut best_idx = 0;
        let mut best_score = 0.0_f64;

        for (i, occ) in occurrences.iter().enumerate() {
            let dist = min_dists[i];
            if dist == 0 {
                continue;
            }
            let count_weight = (occ.count as f64).ln_1p().max(1.0);
            let score = (dist as f64) * count_weight;
            if score > best_score {
                best_score = score;
                best_idx = i;
            }
        }

        if best_score <= 0.0 {
            break;
        }

        let new_col = occurrences[best_idx].color;
        selected.push(new_col);

        for (i, occ) in occurrences.iter().enumerate() {
            let d = color_dist_sq(occ.color, new_col);
            if d < min_dists[i] {
                min_dists[i] = d;
            }
        }
    }

    selected
}

/// Extracts a representative palette from precomputed color occurrences according to `algo`.
pub fn extract_palette_from_occurrences(
    occurrences: &[ColorOccurrence],
    limit: usize,
    algo: PaletteExtractAlgorithm,
) -> Vec<[u8; 4]> {
    let limit = limit.clamp(1, 1024);
    if occurrences.is_empty() {
        return Vec::new();
    }
    match algo {
        PaletteExtractAlgorithm::MostFrequent => extract_by_frequency(occurrences, limit),
        PaletteExtractAlgorithm::MedianCut => extract_by_median_cut(occurrences, limit),
        PaletteExtractAlgorithm::PerceptualDiversity => extract_by_diversity(occurrences, limit),
        PaletteExtractAlgorithm::FirstAppearance => extract_by_appearance(occurrences, limit),
    }
}

/// Extracts a representative palette from an image according to `algo`.
#[allow(dead_code)]
pub fn extract_palette_from_image(
    img: &RgbaImage,
    limit: usize,
    algo: PaletteExtractAlgorithm,
    ignore_transparent: bool,
) -> Vec<[u8; 4]> {
    let occurrences = extract_color_occurrences(img, ignore_transparent);
    extract_palette_from_occurrences(&occurrences, limit, algo)
}

/// Extracts unique non-transparent colors from a `.png` palette image in order of appearance.
#[allow(dead_code)]
pub fn parse_palette_png(png_bytes: &[u8]) -> Result<Vec<[u8; 4]>, String> {
    let img = crate::io::storage::IoManager::decode_image_bytes(png_bytes)
        .map_err(|e| format!("Failed to decode palette PNG: {}", e))?;
    let mut colors = Vec::new();
    for p in img.pixels() {
        if p[3] > 0 {
            let rgba = [p[0], p[1], p[2], 255];
            if !colors.contains(&rgba) {
                colors.push(rgba);
                if colors.len() >= 256 {
                    break;
                }
            }
        }
    }
    if colors.is_empty() {
        return Err(String::from("No opaque colors found in PNG"));
    }
    Ok(colors)
}

/// Encodes palette colors into a `.png` swatch grid image (8 columns, 8x8 px per swatch).
pub fn encode_palette_png(colors: &[[u8; 4]]) -> Result<Vec<u8>, String> {
    let count = colors.len().max(1);
    let cols = count.min(8) as u32;
    let rows = (count as u32).div_ceil(cols).max(1);
    let swatch = 8u32;
    let mut img = RgbaImage::from_pixel(cols * swatch, rows * swatch, Rgba([0, 0, 0, 0]));

    for (idx, &col) in colors.iter().enumerate() {
        let c = (idx as u32) % cols;
        let r = (idx as u32) / cols;
        let ox = c * swatch;
        let oy = r * swatch;
        for dy in 0..swatch {
            for dx in 0..swatch {
                img.put_pixel(ox + dx, oy + dy, Rgba([col[0], col[1], col[2], 255]));
            }
        }
    }

    let mut buf = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut buf);
    img.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to encode palette PNG: {}", e))?;
    Ok(buf)
}

/// Removes duplicate RGBA color slots from `colors`, preserving first-seen order. Returns removed count.
pub fn remove_duplicate_colors(colors: &mut Vec<[u8; 4]>) -> usize {
    let before = colors.len();
    let mut seen: HashSet<[u8; 4]> = HashSet::with_capacity(before);
    colors.retain(|&c| seen.insert(c));
    before.saturating_sub(colors.len())
}

/// Removes palette slots whose RGB colors do not appear among non-transparent pixels in `atlas_rgba`.
/// Preserves at least one slot if `colors` was non-empty. Returns removed count.
pub fn remove_unused_colors(colors: &mut Vec<[u8; 4]>, atlas_rgba: &RgbaImage) -> usize {
    if colors.is_empty() {
        return 0;
    }
    let before = colors.len();
    let mut used_rgb: HashSet<[u8; 3]> = HashSet::new();
    for p in atlas_rgba.pixels() {
        if p[3] > 0 {
            used_rgb.insert([p[0], p[1], p[2]]);
        }
    }
    let fallback = colors[0];
    colors.retain(|c| used_rgb.contains(&[c[0], c[1], c[2]]));
    if colors.is_empty() {
        colors.push(fallback);
    }
    before.saturating_sub(colors.len())
}

pub struct PredefinedPalette {
    pub name: &'static str,
    pub hex_colors: &'static [&'static str],
}

impl PredefinedPalette {
    pub fn to_rgba_vec(&self) -> Vec<[u8; 4]> {
        let mut out = Vec::with_capacity(self.hex_colors.len());
        for &hex_raw in self.hex_colors {
            let hex = hex_raw.trim_start_matches('#');
            if hex.len() == 6 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                ) {
                    out.push([r, g, b, 255]);
                }
            }
        }
        out
    }

    pub fn to_palette_data(&self) -> PaletteData {
        let colors = self.to_rgba_vec();
        PaletteData {
            colors: colors.clone(),
            swaps: vec![PaletteSwap {
                name: String::from(self.name),
                colors,
            }],
            active_swap_index: 0,
            global_color_replace: true,
        }
    }
}

pub const PREDEFINED_PALETTES: &[PredefinedPalette] = &[
    PredefinedPalette {
        name: "Studio Default (16)",
        hex_colors: &[
            "#14121d", "#302c42", "#57526b", "#8c87a2", "#cbc8da", "#f5f4fa", "#bd3744",
            "#e66c4c", "#f5b956", "#8cc758", "#3e966c", "#3476a8", "#58a6e0", "#845cb3",
            "#c470ae", "#945f47",
        ],
    },
    PredefinedPalette {
        name: "DawnBringer (8)",
        hex_colors: &[
            "#000000", "#55415f", "#646964", "#d77355", "#508cd7", "#e6c86e", "#acf5a4",
            "#fbfcfc",
        ],
    },
    PredefinedPalette {
        name: "DawnBringer (16)",
        hex_colors: &[
            "#140c1c", "#442434", "#30346d", "#4e4a4e", "#854c30", "#346524", "#d04648",
            "#757161", "#597dce", "#d27d2c", "#8595a1", "#6daa2c", "#d2aa99", "#6caa96",
            "#d2c9a5", "#ebe4be",
        ],
    },
    PredefinedPalette {
        name: "DawnBringer (32)",
        hex_colors: &[
            "#000000", "#222034", "#45283c", "#663931", "#8f563b", "#df7126", "#d9a066",
            "#eec39a", "#fbf236", "#99e550", "#6abe30", "#37946e", "#4b692f", "#524b24",
            "#323c39", "#3f3f74", "#306082", "#5b6ee1", "#639bff", "#5fcde4", "#cbdbfc",
            "#ffffff", "#9badb7", "#847e87", "#696a6a", "#595652", "#76428a", "#ac3232",
            "#d95763", "#d77643", "#8f974a", "#8a6f30",
        ],
    },
    PredefinedPalette {
        name: "PICO-8 (16)",
        hex_colors: &[
            "#000000", "#1D2B53", "#7E2553", "#008751", "#AB5236", "#5F574F", "#C2C3C7",
            "#FFF1E8", "#FF004D", "#FFA300", "#FFEC27", "#00E436", "#29ADFF", "#83769C",
            "#FF77A8", "#FFCCAA",
        ],
    },
    PredefinedPalette {
        name: "TIC-80 (16)",
        hex_colors: &[
            "#1a1c2c", "#5d275d", "#b13e53", "#ef7d57", "#ffcd75", "#a7f070", "#38b764",
            "#257179", "#29366f", "#3b5dc9", "#41a6f6", "#73eff7", "#f4f4f4", "#94b0c2",
            "#566c86", "#333c57",
        ],
    },
    PredefinedPalette {
        name: "NES (55)",
        hex_colors: &[
            "#000000", "#fcfcfc", "#f8f8f8", "#bcbcbc", "#7c7c7c", "#a4e4fc", "#3cbcfc",
            "#0078f8", "#0000fc", "#b8b8f8", "#6888fc", "#0058f8", "#0000bc", "#d8b8f8",
            "#9878f8", "#6844fc", "#4428bc", "#f8b8f8", "#f878f8", "#d800cc", "#940084",
            "#f8a4c0", "#f85898", "#e40058", "#a80020", "#f0d0b0", "#f87858", "#f83800",
            "#a81000", "#fce0a8", "#fca044", "#e45c10", "#881400", "#f8d878", "#f8b800",
            "#ac7c00", "#503000", "#d8f878", "#b8f818", "#00b800", "#007800", "#b8f8b8",
            "#58d854", "#00a800", "#006800", "#b8f8d8", "#58f898", "#00a844", "#005800",
            "#00fcfc", "#00e8d8", "#008888", "#004058", "#f8d8f8", "#787878",
        ],
    },
    PredefinedPalette {
        name: "SNES (32)",
        hex_colors: &[
            "#000000", "#00021c", "#1c284d", "#343473", "#2d5280", "#4d7a99", "#7497a6",
            "#a3ccd9", "#f0edd8", "#732866", "#a6216e", "#d94c87", "#d9214f", "#f25565",
            "#f27961", "#993649", "#b36159", "#f09c60", "#b38f24", "#b3b324", "#f7c93e",
            "#17735f", "#119955", "#67b31b", "#1ba683", "#47cca9", "#96e3c9", "#2469b3",
            "#0b8be6", "#0bafe6", "#f28d85", "#f0bb90",
        ],
    },
    PredefinedPalette {
        name: "Game Boy (4)",
        hex_colors: &["#2e463d", "#385d49", "#577b46", "#7e8416"],
    },
    PredefinedPalette {
        name: "Game Boy Color (31)",
        hex_colors: &[
            "#f0eeef", "#f2d3c9", "#f1aeb1", "#ed6d8b", "#ee1764", "#942f55", "#8a7ba5",
            "#483e5a", "#fde5a7", "#ebac7d", "#a7888d", "#7a566d", "#34355a", "#a1efee",
            "#2276a4", "#fece7c", "#ed8631", "#ed0d0f", "#721d28", "#efef80", "#95de40",
            "#539a36", "#217319", "#b4561f", "#d0a46d", "#8d7320", "#5a541f", "#e1ebb0",
            "#b3bd85", "#5d7841", "#1b1020",
        ],
    },
    PredefinedPalette {
        name: "Virtual Boy (4)",
        hex_colors: &["#ef0000", "#a40000", "#550000", "#000000"],
    },
    PredefinedPalette {
        name: "Pokémon SGB (4)",
        hex_colors: &["#181010", "#84739c", "#f7b58c", "#ffefff"],
    },
    PredefinedPalette {
        name: "Mario Paint (15)",
        hex_colors: &[
            "#ff0000", "#ff8200", "#fffb00", "#00fb00", "#008242", "#00fbff", "#0000ff",
            "#c64121", "#846100", "#ffc384", "#c600c6", "#000000", "#848284", "#c6c3c6",
            "#fffbff",
        ],
    },
    PredefinedPalette {
        name: "Master System (64)",
        hex_colors: &[
            "#000000", "#550000", "#aa0000", "#ff0000", "#005500", "#555500", "#aa5500",
            "#ff5500", "#00aa00", "#55aa00", "#aaaa00", "#ffaa00", "#00ff00", "#55ff00",
            "#aaff00", "#ffff00", "#000055", "#550055", "#aa0055", "#ff0055", "#005555",
            "#555555", "#aa5555", "#ff5555", "#00aa55", "#55aa55", "#aaaa55", "#ffaa55",
            "#00ff55", "#55ff55", "#aaff55", "#ffff55", "#0000aa", "#5500aa", "#aa00aa",
            "#ff00aa", "#0055aa", "#5555aa", "#aa55aa", "#ff55aa", "#00aaaa", "#55aaaa",
            "#aaaaaa", "#ffaaaa", "#00ffaa", "#55ffaa", "#aaffaa", "#ffffaa", "#0000ff",
            "#5500ff", "#aa00ff", "#ff00ff", "#0055ff", "#5555ff", "#aa55ff", "#ff55ff",
            "#00aaff", "#55aaff", "#aaaaff", "#ffaaff", "#00ffff", "#55ffff", "#aaffff",
            "#ffffff",
        ],
    },
    PredefinedPalette {
        name: "Mega Drive / Genesis (34)",
        hex_colors: &[
            "#2b120d", "#9f1211", "#fc1400", "#fc6a00", "#fcfc00", "#000000", "#330445",
            "#9c0c9c", "#ff099d", "#00072c", "#040085", "#0000ff", "#0066ff", "#67cdfc",
            "#004849", "#067826", "#00c908", "#52ff00", "#c6f022", "#352c2e", "#754944",
            "#ad5950", "#f6757a", "#fac59b", "#693623", "#b0572b", "#e98e42", "#fcb448",
            "#fffcff", "#666688", "#9892ad", "#b8b8d1", "#ddd9e6", "#fcfcfc",
        ],
    },
    PredefinedPalette {
        name: "Atari 2600 (104)",
        hex_colors: &[
            "#000000", "#805800", "#445c00", "#703400", "#006414", "#700014", "#005c5c",
            "#70005c", "#003c70", "#580070", "#002070", "#3c0080", "#000088", "#404040",
            "#947020", "#5c7820", "#885020", "#208034", "#882034", "#207474", "#842074",
            "#1c5888", "#6c2088", "#1c3c88", "#542094", "#20209c", "#6c6c6c", "#a8843c",
            "#74903c", "#a0683c", "#3c9850", "#a03c50", "#3c8c8c", "#943c88", "#3874a0",
            "#803ca0", "#3858a0", "#6c3ca8", "#3c3cb0", "#909090", "#bc9c58", "#8cac58",
            "#b48458", "#58b06c", "#b4586c", "#58a4a4", "#a8589c", "#508cb4", "#9458b4",
            "#5074b4", "#8058bc", "#5858c0", "#b0b0b0", "#ccac70", "#a0c070", "#c89870",
            "#70c484", "#c87084", "#70b8b8", "#b470b0", "#68a4c8", "#a470c8", "#6888c8",
            "#9470cc", "#7070d0", "#c8c8c8", "#dcc084", "#b0d484", "#dcac84", "#84d89c",
            "#dc849c", "#84c8c8", "#c484c0", "#7cb8dc", "#b484dc", "#7ca0dc", "#a884dc",
            "#8484e0", "#dcdcdc", "#ecd09c", "#c0e89c", "#ecc09c", "#9ce8b4", "#ec9cb4",
            "#9cdcdc", "#d09cd0", "#90ccec", "#c49cec", "#90b4ec", "#b89cec", "#9c9cec",
            "#ececec", "#fce0b0", "#d4fcb0", "#fcd4b0", "#b0fcc8", "#fcb0c8", "#b0ecec",
            "#e0b0e0", "#a4e0fc", "#d4b0fc", "#a4c8fc", "#c8b0fc", "#b0b0fc",
        ],
    },
    PredefinedPalette {
        name: "C64 (16)",
        hex_colors: &[
            "#000000", "#626262", "#898989", "#adadad", "#ffffff", "#9f4e44", "#cb7e75",
            "#6d5412", "#a1683c", "#c9d487", "#9ae29b", "#5cab5e", "#6abfc6", "#887ecb",
            "#50459b", "#a057a3",
        ],
    },
    PredefinedPalette {
        name: "ZX Spectrum (15)",
        hex_colors: &[
            "#000000", "#0000d8", "#0000ff", "#d80000", "#ff0000", "#d800d8", "#ff00ff",
            "#00d800", "#00ff00", "#00d8d8", "#00ffff", "#d8d800", "#ffff00", "#d8d8d8",
            "#ffffff",
        ],
    },
    PredefinedPalette {
        name: "CGA (16)",
        hex_colors: &[
            "#000000", "#555555", "#aaaaaa", "#ffffff", "#0000aa", "#5555ff", "#00aa00",
            "#55ff55", "#00aaaa", "#55ffff", "#aa0000", "#ff5555", "#aa00aa", "#ff55ff",
            "#aa5500", "#ffff55",
        ],
    },
    PredefinedPalette {
        name: "EGA (64)",
        hex_colors: &[
            "#000000", "#0000aa", "#00aa00", "#00aaaa", "#aa0000", "#aa00aa", "#aaaa00",
            "#aaaaaa", "#000055", "#0000ff", "#00aa55", "#00aaff", "#aa0055", "#aa00ff",
            "#aaaa55", "#aaaaff", "#005500", "#0055aa", "#00ff00", "#00ffaa", "#aa5500",
            "#aa55aa", "#aaff00", "#aaffaa", "#005555", "#0055ff", "#00ff55", "#00ffff",
            "#aa5555", "#aa55ff", "#aaff55", "#aaffff", "#550000", "#5500aa", "#55aa00",
            "#55aaaa", "#ff0000", "#ff00aa", "#ffaa00", "#ffaaaa", "#550055", "#5500ff",
            "#55aa55", "#55aaff", "#ff0055", "#ff00ff", "#ffaa55", "#ffaaff", "#555500",
            "#5555aa", "#55ff00", "#55ffaa", "#ff5500", "#ff55aa", "#ffff00", "#ffffaa",
            "#555555", "#5555ff", "#55ff55", "#55ffff", "#ff5555", "#ff55ff", "#ffff55",
            "#ffffff",
        ],
    },
    PredefinedPalette {
        name: "Amstrad CPC (27)",
        hex_colors: &[
            "#040404", "#808080", "#ffffff", "#800000", "#ff0000", "#ff8080", "#ff7f00",
            "#ffff80", "#ffff00", "#808000", "#008000", "#01ff00", "#80ff00", "#80ff80",
            "#01ff80", "#008080", "#01ffff", "#80ffff", "#0080ff", "#0000ff", "#00007f",
            "#7f00ff", "#8080ff", "#ff80ff", "#ff00ff", "#ff0080", "#800080",
        ],
    },
    PredefinedPalette {
        name: "MSX (15)",
        hex_colors: &[
            "#000000", "#cacaca", "#ffffff", "#b75e51", "#d96459", "#fe877c", "#cac15e",
            "#ddce85", "#3ca042", "#40b64a", "#73ce7c", "#5955df", "#7e75f0", "#64daee",
            "#b565b3",
        ],
    },
    PredefinedPalette {
        name: "Apple II (15)",
        hex_colors: &[
            "#000000", "#515c16", "#843d52", "#ea7d27", "#514888", "#e85def", "#f5b7c9",
            "#006752", "#00c82c", "#919191", "#c9d199", "#00a6f0", "#98dbc9", "#c8c1f7",
            "#ffffff",
        ],
    },
    PredefinedPalette {
        name: "MacPaint (2)",
        hex_colors: &["#8bc8fe", "#051b2c"],
    },
    PredefinedPalette {
        name: "Intellivision (16)",
        hex_colors: &[
            "#0c0005", "#a7a8a8", "#fffcff", "#ff3e00", "#ffa600", "#faea27", "#00780f",
            "#00a720", "#6ccd30", "#002dff", "#5acbff", "#bd95ff", "#c81a7d", "#ff3276",
            "#3c5800", "#c9d464",
        ],
    },
    PredefinedPalette {
        name: "Windows 95 (256)",
        hex_colors: &[
            "#000000", "#800000", "#008000", "#808000", "#000080", "#800080", "#008080",
            "#c0c0c0", "#c0dcc0", "#a6caf0", "#2a3faa", "#2a3fff", "#2a5f00", "#2a5f55",
            "#2a5faa", "#2a5fff", "#2a7f00", "#2a7f55", "#2a7faa", "#2a7fff", "#2a9f00",
            "#2a9f55", "#2a9faa", "#2a9fff", "#2abf00", "#2abf55", "#2abfaa", "#2abfff",
            "#2adf00", "#2adf55", "#2adfaa", "#2adfff", "#2aff00", "#2aff55", "#2affaa",
            "#2affff", "#550000", "#550055", "#5500aa", "#5500ff", "#551f00", "#551f55",
            "#551faa", "#551fff", "#553f00", "#553f55", "#553faa", "#553fff", "#555f00",
            "#555f55", "#555faa", "#555fff", "#557f00", "#557f55", "#557faa", "#557fff",
            "#559f00", "#559f55", "#559faa", "#559fff", "#55bf00", "#55bf55", "#55bfaa",
            "#55bfff", "#55df00", "#55df55", "#55dfaa", "#55dfff", "#55ff00", "#55ff55",
            "#55ffaa", "#55ffff", "#7f0000", "#7f0055", "#7f00aa", "#7f00ff", "#7f1f00",
            "#7f1f55", "#7f1faa", "#7f1fff", "#7f3f00", "#7f3f55", "#7f3faa", "#7f3fff",
            "#7f5f00", "#7f5f55", "#7f5faa", "#7f5fff", "#7f7f00", "#7f7f55", "#7f7faa",
            "#7f7fff", "#7f9f00", "#7f9f55", "#7f9faa", "#7f9fff", "#7fbf00", "#7fbf55",
            "#7fbfaa", "#7fbfff", "#7fdf00", "#7fdf55", "#7fdfaa", "#7fdfff", "#7fff00",
            "#7fff55", "#7fffaa", "#7fffff", "#aa0000", "#aa0055", "#aa00aa", "#aa00ff",
            "#aa1f00", "#aa1f55", "#aa1faa", "#aa1fff", "#aa3f00", "#aa3f55", "#aa3faa",
            "#aa3fff", "#aa5f00", "#aa5f55", "#aa5faa", "#aa5fff", "#aa7f00", "#aa7f55",
            "#aa7faa", "#aa7fff", "#aa9f00", "#aa9f55", "#aa9faa", "#aa9fff", "#aabf00",
            "#aabf55", "#aabfaa", "#aabfff", "#aadf00", "#aadf55", "#aadfaa", "#aadfff",
            "#aaff00", "#aaff55", "#aaffaa", "#aaffff", "#d40000", "#d40055", "#d400aa",
            "#d400ff", "#d41f00", "#d41f55", "#d41faa", "#d41fff", "#d43f00", "#d43f55",
            "#d43faa", "#d43fff", "#d45f00", "#d45f55", "#d45faa", "#d45fff", "#d47f00",
            "#d47f55", "#d47faa", "#d47fff", "#d49f00", "#d49f55", "#d49faa", "#d49fff",
            "#d4bf00", "#d4bf55", "#d4bfaa", "#d4bfff", "#d4df00", "#d4df55", "#d4dfaa",
            "#d4dfff", "#d4ff00", "#d4ff55", "#d4ffaa", "#d4ffff", "#ff0055", "#ff00aa",
            "#ff1f00", "#ff1f55", "#ff1faa", "#ff1fff", "#ff3f00", "#ff3f55", "#ff3faa",
            "#ff3fff", "#ff5f00", "#ff5f55", "#ff5faa", "#ff5fff", "#ff7f00", "#ff7f55",
            "#ff7faa", "#ff7fff", "#ff9f00", "#ff9f55", "#ff9faa", "#ff9fff", "#ffbf00",
            "#ffbf55", "#ffbfaa", "#ffbfff", "#ffdf00", "#ffdf55", "#ffdfaa", "#ffdfff",
            "#ffff55", "#ffffaa", "#ccccff", "#ffccff", "#33ffff", "#66ffff", "#99ffff",
            "#ccffff", "#007f00", "#007f55", "#007faa", "#007fff", "#009f00", "#009f55",
            "#009faa", "#009fff", "#00bf00", "#00bf55", "#00bfaa", "#00bfff", "#00df00",
            "#00df55", "#00dfaa", "#00dfff", "#00ff55", "#00ffaa", "#2a0000", "#2a0055",
            "#2a00aa", "#2a00ff", "#2a1f00", "#2a1f55", "#2a1faa", "#2a1fff", "#2a3f00",
            "#2a3f55", "#fffbf0", "#a0a0a4", "#808080", "#ff0000", "#00ff00", "#ffff00",
            "#0000ff", "#ff00ff", "#00ffff", "#ffffff",
        ],
    },
];

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let h = if delta <= 1e-5 {
        0.0
    } else if (max - rf).abs() <= 1e-5 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() <= 1e-5 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };

    let s = if max <= 1e-5 { 0.0 } else { delta / max };
    (h, s, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h_norm = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h_norm / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = if h_norm < 60.0 {
        (c, x, 0.0)
    } else if h_norm < 120.0 {
        (x, c, 0.0)
    } else if h_norm < 180.0 {
        (0.0, c, x)
    } else if h_norm < 240.0 {
        (0.0, x, c)
    } else if h_norm < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let r = ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    let g = ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (r, g, b)
}

/// Generates `steps` intermediate colors between `start` and `end` with a parabolic `hue_shift_deg` curve.
pub fn generate_color_ramp(
    start: [u8; 4],
    end: [u8; 4],
    steps: u32,
    hue_shift_deg: f32,
) -> Vec<[u8; 4]> {
    let count = steps.clamp(1, 32);
    let (h0, s0, v0) = rgb_to_hsv(start[0], start[1], start[2]);
    let (h1, s1, v1) = rgb_to_hsv(end[0], end[1], end[2]);

    // Shortest angular hue difference in [-180, 180]
    let mut dh = (h1 - h0).rem_euclid(360.0);
    if dh > 180.0 {
        dh -= 360.0;
    }

    let mut ramp = Vec::with_capacity(count as usize);
    for i in 1..=count {
        let t = i as f32 / (count + 1) as f32;
        let bell = 4.0 * t * (1.0 - t);
        let h = h0 + dh * t + hue_shift_deg * bell;
        let s = (s0 + (s1 - s0) * t).clamp(0.0, 1.0);
        let v = (v0 + (v1 - v0) * t).clamp(0.0, 1.0);
        let (r, g, b) = hsv_to_rgb(h, s, v);
        ramp.push([r, g, b, 255]);
    }
    ramp
}

/// Replaces all occurrences of `old_col` with `new_col` across the entire `atlas_rgba`.
pub fn replace_color_in_atlas(
    atlas_rgba: &mut RgbaImage,
    old_col: [u8; 4],
    new_col: [u8; 4],
) -> bool {
    if old_col == new_col {
        return false;
    }
    let target = Rgba(old_col);
    let replacement = Rgba(new_col);
    let mut changed = false;

    for pixel in atlas_rgba.pixels_mut() {
        if *pixel == target {
            *pixel = replacement;
            changed = true;
        }
    }
    changed
}

/// Remaps pixels across `atlas_rgba` from `from_colors` slots to `to_colors` slots in a single pass.
pub fn apply_palette_swap_to_atlas(
    atlas_rgba: &mut RgbaImage,
    from_colors: &[[u8; 4]],
    to_colors: &[[u8; 4]],
) -> bool {
    let len = from_colors.len().min(to_colors.len());
    if len == 0 {
        return false;
    }

    let mut remap = std::collections::HashMap::with_capacity(len);
    for (&src, &dst) in from_colors[..len].iter().zip(&to_colors[..len]) {
        remap.entry(src).or_insert(dst);
    }
    remap.retain(|k, v| k != v);
    if remap.is_empty() {
        return false;
    }

    let mut changed = false;
    for pixel in atlas_rgba.pixels_mut() {
        if pixel[3] == 0 {
            continue;
        }
        if let Some(&mapped) = remap.get(&pixel.0) {
            *pixel = Rgba(mapped);
            changed = true;
        }
    }
    changed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaletteSortCriterion {
    Hue,
    Luminance,
    Saturation,
    Reverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaletteDitherMode {
    None,
    Bayer2x2,
    Bayer4x4,
    Bayer8x8,
    FloydSteinberg,
    Atkinson,
    Burkes,
    SierraLite,
    Stucki,
    BlueNoise,
    Scanline,
}

pub const BAYER_2X2: [[f32; 2]; 2] = [
    [0.0 / 4.0, 2.0 / 4.0],
    [3.0 / 4.0, 1.0 / 4.0],
];

pub const BLUE_NOISE_8X8: [[f32; 8]; 8] = [
    [34.0 / 64.0, 29.0 / 64.0, 17.0 / 64.0, 21.0 / 64.0, 30.0 / 64.0, 35.0 / 64.0, 12.0 / 64.0,  6.0 / 64.0],
    [10.0 / 64.0, 47.0 / 64.0, 61.0 / 64.0,  8.0 / 64.0, 57.0 / 64.0, 43.0 / 64.0, 55.0 / 64.0, 25.0 / 64.0],
    [50.0 / 64.0,  2.0 / 64.0, 39.0 / 64.0, 52.0 / 64.0, 19.0 / 64.0,  4.0 / 64.0, 32.0 / 64.0, 62.0 / 64.0],
    [23.0 / 64.0, 41.0 / 64.0, 15.0 / 64.0, 27.0 / 64.0, 45.0 / 64.0, 60.0 / 64.0, 14.0 / 64.0, 48.0 / 64.0],
    [58.0 / 64.0, 33.0 / 64.0, 54.0 / 64.0,  0.0 / 64.0, 37.0 / 64.0, 24.0 / 64.0, 51.0 / 64.0,  9.0 / 64.0],
    [ 7.0 / 64.0, 18.0 / 64.0, 44.0 / 64.0, 28.0 / 64.0, 13.0 / 64.0, 49.0 / 64.0,  3.0 / 64.0, 36.0 / 64.0],
    [46.0 / 64.0, 63.0 / 64.0, 11.0 / 64.0, 56.0 / 64.0, 40.0 / 64.0, 20.0 / 64.0, 59.0 / 64.0, 26.0 / 64.0],
    [22.0 / 64.0, 38.0 / 64.0,  5.0 / 64.0, 31.0 / 64.0, 16.0 / 64.0, 53.0 / 64.0,  1.0 / 64.0, 42.0 / 64.0],
];

impl PaletteDitherMode {
    pub fn is_diffusion(self) -> bool {
        matches!(
            self,
            PaletteDitherMode::FloydSteinberg
                | PaletteDitherMode::Atkinson
                | PaletteDitherMode::Burkes
                | PaletteDitherMode::SierraLite
                | PaletteDitherMode::Stucki
        )
    }

    pub fn diffusion_weights(self) -> &'static [(i32, i32, f32)] {
        match self {
            PaletteDitherMode::FloydSteinberg => &[
                (1, 0, 7.0 / 16.0),
                (-1, 1, 3.0 / 16.0),
                (0, 1, 5.0 / 16.0),
                (1, 1, 1.0 / 16.0),
            ],
            PaletteDitherMode::Atkinson => &[
                (1, 0, 1.0 / 8.0),
                (2, 0, 1.0 / 8.0),
                (-1, 1, 1.0 / 8.0),
                (0, 1, 1.0 / 8.0),
                (1, 1, 1.0 / 8.0),
                (0, 2, 1.0 / 8.0),
            ],
            PaletteDitherMode::Burkes => &[
                (1, 0, 8.0 / 32.0),
                (2, 0, 4.0 / 32.0),
                (-2, 1, 2.0 / 32.0),
                (-1, 1, 4.0 / 32.0),
                (0, 1, 8.0 / 32.0),
                (1, 1, 4.0 / 32.0),
                (2, 1, 2.0 / 32.0),
            ],
            PaletteDitherMode::SierraLite => &[
                (1, 0, 2.0 / 4.0),
                (-1, 1, 1.0 / 4.0),
                (0, 1, 1.0 / 4.0),
            ],
            PaletteDitherMode::Stucki => &[
                (1, 0, 8.0 / 42.0),
                (2, 0, 4.0 / 42.0),
                (-2, 1, 2.0 / 42.0),
                (-1, 1, 4.0 / 42.0),
                (0, 1, 8.0 / 42.0),
                (1, 1, 4.0 / 42.0),
                (2, 1, 2.0 / 42.0),
                (-2, 2, 1.0 / 42.0),
                (-1, 2, 2.0 / 42.0),
                (0, 2, 4.0 / 42.0),
                (1, 2, 2.0 / 42.0),
                (2, 2, 1.0 / 42.0),
            ],
            _ => &[],
        }
    }
}

/// Converts RGB [0..255] to HSL (Hue: 0..360°, Saturation: 0..1, Lightness: 0..1).
pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let l = (max + min) * 0.5;

    if delta < 1e-5 {
        return (0.0, 0.0, l);
    }

    let s = if l < 0.5 {
        delta / (max + min)
    } else {
        delta / (2.0 - max - min)
    };

    let mut h = if (max - rf).abs() < 1e-5 {
        (gf - bf) / delta
    } else if (max - gf).abs() < 1e-5 {
        2.0 + (bf - rf) / delta
    } else {
        4.0 + (rf - gf) / delta
    };

    h *= 60.0;
    if h < 0.0 {
        h += 360.0;
    }

    (h, s, l)
}

/// Converts HSL (Hue: 0..360°, Saturation: 0..1, Lightness: 0..1) to RGB [0..255].
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    if s <= 0.0 {
        let val = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return (val, val, val);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let h_norm = (h / 360.0).rem_euclid(1.0);

    let hue_to_rgb = |mut t: f32| -> f32 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            return p + (q - p) * 6.0 * t;
        }
        if t < 1.0 / 2.0 {
            return q;
        }
        if t < 2.0 / 3.0 {
            return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
        }
        p
    };

    let r = (hue_to_rgb(h_norm + 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u8;
    let g = (hue_to_rgb(h_norm) * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = (hue_to_rgb(h_norm - 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u8;
    (r, g, b)
}

/// Perceptual luminance calculation (ITU-R BT.601).
pub fn color_luminance(c: [u8; 4]) -> f32 {
    0.299 * (c[0] as f32) + 0.587 * (c[1] as f32) + 0.114 * (c[2] as f32)
}

/// Checks whether a color is considered neutral/achromatic (black, white, or gray)
/// so that it doesn't get assigned arbitrary hue and pollute chromatic sorting.
pub fn is_color_neutral(c: [u8; 4]) -> bool {
    let r = c[0] as i32;
    let g = c[1] as i32;
    let b = c[2] as i32;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    // Extreme darks (almost black) or extreme brights (almost white)
    if max <= 16 || min >= 245 {
        return true;
    }

    // Low chroma delta between RGB components
    if delta <= 12 {
        return true;
    }

    // In HSL terms: low saturation (< 0.12)
    let (_, s, _) = rgb_to_hsl(c[0], c[1], c[2]);
    s < 0.12
}

/// Perceptual saturation / colorfulness calculation.
/// Uses perceptual chroma weighted by lightness (so darks/shadows and blown-out whites don't dominate),
/// combined with HSV saturation to reflect real colorfulness to the human eye.
pub fn color_saturation(c: [u8; 4]) -> f32 {
    let r = c[0] as f32;
    let g = c[1] as f32;
    let b = c[2] as f32;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let chroma = max - min; // 0..255

    if max <= 16.0 || min >= 245.0 || chroma < 3.0 {
        return 0.0;
    }

    // HSV saturation: chroma / max (0.0..1.0)
    let s_hsv = chroma / max;

    // Perceptual bell curve around midtones (lightness 0.2..0.8 is where saturation is most visible)
    let lum = color_luminance(c) / 255.0; // 0.0..1.0
    let weight = if lum < 0.5 {
        (lum / 0.5).powf(0.8) // taper off smoothly to black
    } else {
        ((1.0 - lum) / 0.5).powf(0.8) // taper off smoothly to white
    };

    // Combined metric: pure gray = 0.0, vivid colors in midtones = up to ~255.0
    chroma * (0.3 + 0.7 * s_hsv) * (0.2 + 0.8 * weight)
}

/// Sorts the palette colors in place according to the chosen criterion.
pub fn sort_palette_colors(colors: &mut [ [u8; 4] ], criterion: PaletteSortCriterion) {
    match criterion {
        PaletteSortCriterion::Reverse => {
            colors.reverse();
        }
        PaletteSortCriterion::Hue => {
            colors.sort_by(|a, b| {
                let neutral_a = is_color_neutral(*a);
                let neutral_b = is_color_neutral(*b);

                match (neutral_a, neutral_b) {
                    // Neutrals (blacks, grays, whites) go to the front, sorted by luminance
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    (true, true) => {
                        let la = color_luminance(*a);
                        let lb = color_luminance(*b);
                        la.total_cmp(&lb)
                    }
                    (false, false) => {
                        let (ha, _, la) = rgb_to_hsl(a[0], a[1], a[2]);
                        let (hb, _, lb) = rgb_to_hsl(b[0], b[1], b[2]);

                        // Quantize hue into bins (~12 degrees) so colors of the same general hue
                        // family form neat gradient runs sorted by luminance/chroma
                        let bin_a = (ha / 12.0).floor() as i32;
                        let bin_b = (hb / 12.0).floor() as i32;

                        bin_a
                            .cmp(&bin_b)
                            .then_with(|| ha.total_cmp(&hb))
                            .then_with(|| la.total_cmp(&lb))
                            .then_with(|| color_saturation(*a).total_cmp(&color_saturation(*b)))
                    }
                }
            });
        }
        PaletteSortCriterion::Luminance => {
            colors.sort_by(|a, b| {
                let la = color_luminance(*a);
                let lb = color_luminance(*b);
                la.total_cmp(&lb)
                    .then_with(|| {
                        let (ha, _, _) = rgb_to_hsl(a[0], a[1], a[2]);
                        let (hb, _, _) = rgb_to_hsl(b[0], b[1], b[2]);
                        ha.total_cmp(&hb)
                    })
                    .then_with(|| color_saturation(*a).total_cmp(&color_saturation(*b)))
            });
        }
        PaletteSortCriterion::Saturation => {
            colors.sort_by(|a, b| {
                let sa = color_saturation(*a);
                let sb = color_saturation(*b);
                let neutral_a = sa < 1.0;
                let neutral_b = sb < 1.0;

                match (neutral_a, neutral_b) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    (true, true) => {
                        let la = color_luminance(*a);
                        let lb = color_luminance(*b);
                        la.total_cmp(&lb)
                    }
                    (false, false) => {
                        // Sort by saturation bin (~15 units) first, then within bin by hue -> luminance
                        let bin_a = (sa / 15.0).floor() as i32;
                        let bin_b = (sb / 15.0).floor() as i32;
                        bin_a
                            .cmp(&bin_b)
                            .then_with(|| sa.total_cmp(&sb))
                            .then_with(|| {
                                let (ha, _, _) = rgb_to_hsl(a[0], a[1], a[2]);
                                let (hb, _, _) = rgb_to_hsl(b[0], b[1], b[2]);
                                ha.total_cmp(&hb)
                            })
                            .then_with(|| {
                                let la = color_luminance(*a);
                                let lb = color_luminance(*b);
                                la.total_cmp(&lb)
                            })
                    }
                }
            });
        }
    }
}

/// Finds the nearest color in `palette` matching `target` using human perceptual redmean distance.
pub fn nearest_palette_color_rgb(target: [u8; 4], palette: &[[u8; 4]]) -> [u8; 4] {
    if palette.is_empty() {
        return target;
    }
    if target[3] == 0 {
        return [0, 0, 0, 0];
    }
    let tr = target[0] as i32;
    let tg = target[1] as i32;
    let tb = target[2] as i32;

    let mut best_col = palette[0];
    let mut best_dist = i32::MAX;

    for &col in palette {
        let dr = tr - col[0] as i32;
        let dg = tg - col[1] as i32;
        let db = tb - col[2] as i32;

        if dr == 0 && dg == 0 && db == 0 {
            return [col[0], col[1], col[2], target[3]];
        }

        let r_mean = (tr + col[0] as i32) >> 1;
        let weight_r = 512 + r_mean;
        let weight_g = 1024;
        let weight_b = 767 - r_mean;

        let dg2 = dg * dg;
        if weight_g * dg2 >= best_dist {
            continue;
        }

        let dist = weight_r * dr * dr + weight_g * dg2 + weight_b * db * db;
        if dist < best_dist {
            best_dist = dist;
            best_col = col;
        }
    }
    [best_col[0], best_col[1], best_col[2], target[3]]
}

/// High-performance cache for color matching against a palette.
///
/// Employs a 4096-entry direct-mapped cache indexed by a hash of the RGB triplet.
/// In typical pixel art or dithered operations, this achieves a 95%+ cache hit rate,
/// speeding up batch palette remapping by orders of magnitude.
pub struct PaletteColorMatcher<'a> {
    palette: &'a [[u8; 4]],
    cache_keys: Vec<u32>,
    cache_vals: Vec<[u8; 4]>,
}

impl<'a> PaletteColorMatcher<'a> {
    pub fn new(palette: &'a [[u8; 4]]) -> Self {
        Self {
            palette,
            cache_keys: vec![0; 4096],
            cache_vals: vec![[0; 4]; 4096],
        }
    }

    #[inline(always)]
    pub fn match_color(&mut self, target: [u8; 4]) -> [u8; 4] {
        if target[3] == 0 {
            return [0, 0, 0, 0];
        }
        let key = ((target[0] as u32) << 16)
            | ((target[1] as u32) << 8)
            | (target[2] as u32)
            | 0x8000_0000;
        let idx = ((target[0] as usize).wrapping_mul(33)
            ^ (target[1] as usize).wrapping_mul(17)
            ^ (target[2] as usize))
            & 4095;

        if self.cache_keys[idx] == key {
            let mut res = self.cache_vals[idx];
            res[3] = target[3];
            return res;
        }

        let mapped = nearest_palette_color_rgb(target, self.palette);
        self.cache_keys[idx] = key;
        self.cache_vals[idx] = mapped;
        mapped
    }
}

/// Snaps pixel colors within the specified region/frame to nearest palette colors,
/// with optional Bayer dithering and selection boundary constraint.
#[allow(dead_code, clippy::too_many_arguments)]
pub fn remap_pixels_to_palette(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    width: u32,
    height: u32,
    palette: &[[u8; 4]],
    dither: PaletteDitherMode,
    dither_strength: f32,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    let mut matcher = PaletteColorMatcher::new(palette);
    remap_pixels_to_palette_with_matcher(
        atlas_rgba,
        origin_x,
        origin_y,
        width,
        height,
        &mut matcher,
        dither,
        dither_strength,
        selection,
    )
}

/// Snaps pixel colors using a shared `PaletteColorMatcher` to maximize cache hits across multiple frames.
#[allow(clippy::too_many_arguments)]
pub fn remap_pixels_to_palette_with_matcher(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    width: u32,
    height: u32,
    matcher: &mut PaletteColorMatcher<'_>,
    dither: PaletteDitherMode,
    dither_strength: f32,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    if matcher.palette.is_empty() || width == 0 || height == 0 {
        return false;
    }
    let atlas_w = atlas_rgba.width();
    let atlas_h = atlas_rgba.height();
    let mut changed = false;

    let use_diffusion = dither.is_diffusion();
    let mut err_buf: Vec<[f32; 3]> = if use_diffusion {
        vec![[0.0, 0.0, 0.0]; (width * height) as usize]
    } else {
        Vec::new()
    };

    for ly in 0..height {
        let gy = origin_y + ly;
        if gy >= atlas_h {
            break;
        }
        for lx in 0..width {
            let gx = origin_x + lx;
            if gx >= atlas_w {
                break;
            }
            if let Some(sel) = selection {
                if !sel.contains(&(lx as i32, ly as i32)) {
                    continue;
                }
            }

            let cur = *atlas_rgba.get_pixel(gx, gy);
            if cur[3] == 0 {
                continue;
            }
            let cur_arr = [cur[0], cur[1], cur[2], cur[3]];
            let mut pr = cur_arr[0] as f32;
            let mut pg = cur_arr[1] as f32;
            let mut pb = cur_arr[2] as f32;
            if use_diffusion {
                let err_idx = (ly * width + lx) as usize;
                let err = err_buf[err_idx];
                pr = (pr + err[0]).clamp(0.0, 255.0);
                pg = (pg + err[1]).clamp(0.0, 255.0);
                pb = (pb + err[2]).clamp(0.0, 255.0);
            }
            let candidate = [pr as u8, pg as u8, pb as u8, cur_arr[3]];

            let mapped = match dither {
                PaletteDitherMode::None => matcher.match_color(cur_arr),
                PaletteDitherMode::Bayer2x2 => {
                    let d = (BAYER_2X2[(ly % 2) as usize][(lx % 2) as usize] - 0.5) * dither_strength;
                    let r = (cur_arr[0] as f32 + d).clamp(0.0, 255.0) as u8;
                    let g = (cur_arr[1] as f32 + d).clamp(0.0, 255.0) as u8;
                    let b = (cur_arr[2] as f32 + d).clamp(0.0, 255.0) as u8;
                    matcher.match_color([r, g, b, cur_arr[3]])
                }
                PaletteDitherMode::Bayer4x4 => {
                    let d = (crate::tools::fill::BAYER_4X4[(ly % 4) as usize][(lx % 4) as usize] - 0.5) * dither_strength;
                    let r = (cur_arr[0] as f32 + d).clamp(0.0, 255.0) as u8;
                    let g = (cur_arr[1] as f32 + d).clamp(0.0, 255.0) as u8;
                    let b = (cur_arr[2] as f32 + d).clamp(0.0, 255.0) as u8;
                    matcher.match_color([r, g, b, cur_arr[3]])
                }
                PaletteDitherMode::Bayer8x8 => {
                    let d = (crate::tools::fill::BAYER_8X8[(ly % 8) as usize][(lx % 8) as usize] - 0.5) * dither_strength;
                    let r = (cur_arr[0] as f32 + d).clamp(0.0, 255.0) as u8;
                    let g = (cur_arr[1] as f32 + d).clamp(0.0, 255.0) as u8;
                    let b = (cur_arr[2] as f32 + d).clamp(0.0, 255.0) as u8;
                    matcher.match_color([r, g, b, cur_arr[3]])
                }
                PaletteDitherMode::BlueNoise => {
                    let d = (BLUE_NOISE_8X8[(ly % 8) as usize][(lx % 8) as usize] - 0.5) * dither_strength;
                    let r = (cur_arr[0] as f32 + d).clamp(0.0, 255.0) as u8;
                    let g = (cur_arr[1] as f32 + d).clamp(0.0, 255.0) as u8;
                    let b = (cur_arr[2] as f32 + d).clamp(0.0, 255.0) as u8;
                    matcher.match_color([r, g, b, cur_arr[3]])
                }
                PaletteDitherMode::Scanline => {
                    let d = if (ly % 2) == 0 { 0.5 } else { -0.5 } * dither_strength;
                    let r = (cur_arr[0] as f32 + d).clamp(0.0, 255.0) as u8;
                    let g = (cur_arr[1] as f32 + d).clamp(0.0, 255.0) as u8;
                    let b = (cur_arr[2] as f32 + d).clamp(0.0, 255.0) as u8;
                    matcher.match_color([r, g, b, cur_arr[3]])
                }
                mode if mode.is_diffusion() => {
                    let chosen = matcher.match_color(candidate);
                    let strength_factor = (dither_strength / 32.0).clamp(0.0, 2.0);
                    let diff_r = (pr - chosen[0] as f32) * strength_factor;
                    let diff_g = (pg - chosen[1] as f32) * strength_factor;
                    let diff_b = (pb - chosen[2] as f32) * strength_factor;
                    let diff = [diff_r, diff_g, diff_b];

                    for &(dx, dy, w) in mode.diffusion_weights() {
                        let nx = lx as i32 + dx;
                        let ny = ly as i32 + dy;
                        if nx >= 0 && nx < width as i32 && ny >= 0 && ny < height as i32 {
                            let n_idx = (ny as u32 * width + nx as u32) as usize;
                            err_buf[n_idx][0] += diff[0] * w;
                            err_buf[n_idx][1] += diff[1] * w;
                            err_buf[n_idx][2] += diff[2] * w;
                        }
                    }
                    chosen
                }
                _ => matcher.match_color(cur_arr),
            };
            if mapped != cur_arr {
                atlas_rgba.put_pixel(gx, gy, Rgba(mapped));
                changed = true;
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex_and_pal() {
        let hex_txt = "#14121d\n302c42\n// comment\n";
        let parsed = parse_palette_hex_or_pal_helper(hex_txt);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], [0x14, 0x12, 0x1d, 255]);

        let pal_txt = "JASC-PAL\n0100\n2\n255 128 0\n10 20 30\n";
        let parsed_pal = parse_palette_text(pal_txt);
        assert_eq!(parsed_pal.len(), 2);
        assert_eq!(parsed_pal[0], [255, 128, 0, 255]);
    }

    fn parse_palette_hex_or_pal_helper(s: &str) -> Vec<[u8; 4]> {
        parse_palette_text(s)
    }

    #[test]
    fn test_generate_color_ramp() {
        let ramp = generate_color_ramp([20, 20, 40, 255], [220, 220, 240, 255], 3, 15.0);
        assert_eq!(ramp.len(), 3);
        assert!(ramp[0][2] < ramp[2][2]);
    }

    #[test]
    fn test_palette_swaps_rename_and_apply() {
        let mut atlas = RgbaImage::new(2, 1);
        atlas.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        atlas.put_pixel(1, 0, Rgba([0, 255, 0, 255]));

        let mut config = PaletteData {
            colors: vec![[255, 0, 0, 255], [0, 255, 0, 255]],
            swaps: vec![
                PaletteSwap {
                    name: "Default".to_string(),
                    colors: vec![[255, 0, 0, 255], [0, 255, 0, 255]],
                },
                PaletteSwap {
                    name: "Inverted".to_string(),
                    colors: vec![[0, 255, 0, 255], [255, 0, 0, 255]],
                },
            ],
            ..Default::default()
        };

        // Rename skin
        config.swaps[1].name = "Alt Hero".to_string();
        assert_eq!(config.swaps[1].name, "Alt Hero");

        // Swap to Alt Hero
        assert!(apply_palette_swap_to_atlas(
            &mut atlas,
            &config.swaps[0].colors,
            &config.swaps[1].colors,
        ));
        assert_eq!(*atlas.get_pixel(0, 0), Rgba([0, 255, 0, 255]));
        assert_eq!(*atlas.get_pixel(1, 0), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn test_format_palette_gpl() {
        let colors = vec![[255, 0, 0, 255], [0, 255, 0, 255]];
        let gpl = format_palette_gpl("HeroPalette", &colors);
        assert!(gpl.starts_with("GIMP Palette"));
        assert!(gpl.contains("Name: HeroPalette"));
        assert!(gpl.contains("255   0   0"));
    }

    #[test]
    fn test_palette_sort_and_remap() {
        let mut cols = vec![
            [255, 255, 255, 255], // White
            [0, 0, 0, 255],       // Black
            [0, 0, 255, 255],     // Blue
            [255, 0, 0, 255],     // Red
            [0, 255, 0, 255],     // Green
        ];

        // Sort by luminance: Black is darkest, White is lightest
        sort_palette_colors(&mut cols, PaletteSortCriterion::Luminance);
        assert_eq!(cols[0], [0, 0, 0, 255]);
        assert_eq!(*cols.last().unwrap(), [255, 255, 255, 255]);

        // Reverse: White first, Black last
        sort_palette_colors(&mut cols, PaletteSortCriterion::Reverse);
        assert_eq!(cols[0], [255, 255, 255, 255]);
        assert_eq!(*cols.last().unwrap(), [0, 0, 0, 255]);

        // Hue sort: Neutrals (Black, White) come first, followed by chromatic colors
        let mut hue_cols = vec![
            [128, 0, 0, 255],     // Dark Red
            [5, 5, 5, 255],       // Near Black (Neutral)
            [0, 255, 0, 255],     // Green
            [250, 250, 250, 255], // Near White (Neutral)
            [255, 0, 0, 255],     // Bright Red
            [0, 0, 255, 255],     // Blue
        ];
        sort_palette_colors(&mut hue_cols, PaletteSortCriterion::Hue);
        // Neutrals first
        assert_eq!(hue_cols[0], [5, 5, 5, 255]);
        assert_eq!(hue_cols[1], [250, 250, 250, 255]);
        // Red colors grouped together
        assert_eq!(hue_cols[2], [128, 0, 0, 255]);
        assert_eq!(hue_cols[3], [255, 0, 0, 255]);
        // Green then Blue
        assert_eq!(hue_cols[4], [0, 255, 0, 255]);
        assert_eq!(hue_cols[5], [0, 0, 255, 255]);

        // Saturation sort: Pure neutrals have chroma 0, followed by low chroma, then high chroma
        let mut sat_cols = vec![
            [255, 0, 0, 255],   // Chroma = 255
            [10, 10, 10, 255],  // Chroma = 0
            [100, 90, 90, 255], // Chroma = 10
            [200, 50, 50, 255], // Chroma = 150
        ];
        sort_palette_colors(&mut sat_cols, PaletteSortCriterion::Saturation);
        assert_eq!(sat_cols[0], [10, 10, 10, 255]);
        assert_eq!(sat_cols[1], [100, 90, 90, 255]);
        assert_eq!(sat_cols[2], [200, 50, 50, 255]);
        assert_eq!(sat_cols[3], [255, 0, 0, 255]);

        // Nearest palette color test
        let palette = vec![[255, 0, 0, 255], [0, 0, 255, 255]];
        let red_approx = nearest_palette_color_rgb([240, 20, 10, 255], &palette);
        assert_eq!(red_approx, [255, 0, 0, 255]);

        let blue_approx = nearest_palette_color_rgb([15, 10, 245, 255], &palette);
        assert_eq!(blue_approx, [0, 0, 255, 255]);

        // Remap pixels
        let mut img = RgbaImage::new(2, 2);
        img.put_pixel(0, 0, Rgba([230, 15, 10, 255]));
        img.put_pixel(1, 0, Rgba([10, 15, 230, 255]));
        img.put_pixel(0, 1, Rgba([0, 0, 0, 0])); // transparent

        assert!(remap_pixels_to_palette(
            &mut img,
            0,
            0,
            2,
            2,
            &palette,
            PaletteDitherMode::None,
            16.0,
            None
        ));
        assert_eq!(*img.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
        assert_eq!(*img.get_pixel(1, 0), Rgba([0, 0, 255, 255]));
        assert_eq!(*img.get_pixel(0, 1), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_predefined_palettes_validity() {
        assert!(PREDEFINED_PALETTES.len() >= 26);
        let names: Vec<&str> = PREDEFINED_PALETTES.iter().map(|p| p.name).collect();
        assert!(names.contains(&"DawnBringer (8)"));
        assert!(names.contains(&"DawnBringer (16)"));
        assert!(names.contains(&"DawnBringer (32)"));
        assert!(names.contains(&"Windows 95 (256)"));

        for p in PREDEFINED_PALETTES {
            assert!(!p.hex_colors.is_empty(), "Palette {} is empty", p.name);
            let colors = p.to_rgba_vec();
            assert_eq!(
                colors.len(),
                p.hex_colors.len(),
                "Palette {} failed to parse some colors",
                p.name
            );
        }

        let win95 = PREDEFINED_PALETTES
            .iter()
            .find(|p| p.name == "Windows 95 (256)")
            .expect("Windows 95 (256) palette not found");
        assert_eq!(win95.hex_colors.len(), 256);
    }

    #[test]
    fn test_palette_extraction_algorithms() {
        // Create an image:
        // 100 pixels of black [0, 0, 0, 255]
        // 50 pixels of dark gray [50, 50, 50, 255]
        // 10 pixels of white [255, 255, 255, 255]
        // 1 pixel of vivid red [255, 0, 0, 255]
        let mut img = RgbaImage::new(161, 1);
        let mut x = 0;
        for _ in 0..100 {
            img.put_pixel(x, 0, Rgba([0, 0, 0, 255]));
            x += 1;
        }
        for _ in 0..50 {
            img.put_pixel(x, 0, Rgba([50, 50, 50, 255]));
            x += 1;
        }
        for _ in 0..10 {
            img.put_pixel(x, 0, Rgba([255, 255, 255, 255]));
            x += 1;
        }
        img.put_pixel(x, 0, Rgba([255, 0, 0, 255]));

        let occ = extract_color_occurrences(&img, true);
        assert_eq!(occ.len(), 4);

        // 1. MostFrequent with limit 2: should pick Black (100) and Dark Gray (50)
        let top2 = extract_palette_from_occurrences(&occ, 2, PaletteExtractAlgorithm::MostFrequent);
        assert_eq!(top2.len(), 2);
        assert_eq!(top2[0], [0, 0, 0, 255]);
        assert_eq!(top2[1], [50, 50, 50, 255]);

        // 2. FirstAppearance: Black, Gray, White, Red
        let first3 = extract_palette_from_occurrences(&occ, 3, PaletteExtractAlgorithm::FirstAppearance);
        assert_eq!(first3.len(), 3);
        assert_eq!(first3[0], [0, 0, 0, 255]);
        assert_eq!(first3[1], [50, 50, 50, 255]);
        assert_eq!(first3[2], [255, 255, 255, 255]);

        // 3. PerceptualDiversity with limit 3: should pick Black, then White/Red (high perceptual distance)
        let div3 = extract_palette_from_occurrences(&occ, 3, PaletteExtractAlgorithm::PerceptualDiversity);
        assert_eq!(div3.len(), 3);
        assert_eq!(div3[0], [0, 0, 0, 255]);
        assert!(div3.contains(&[255, 255, 255, 255]));

        // 4. MedianCut with limit 2: should produce 2 quantized clusters
        let med2 = extract_palette_from_occurrences(&occ, 2, PaletteExtractAlgorithm::MedianCut);
        assert_eq!(med2.len(), 2);
    }

    #[test]
    fn test_palette_matcher_large_palette_remap_performance() {
        // Generate a synthetic 1024-color palette
        let mut large_palette = Vec::with_capacity(1024);
        for i in 0..1024 {
            let r = ((i * 7) % 256) as u8;
            let g = ((i * 13) % 256) as u8;
            let b = ((i * 19) % 256) as u8;
            large_palette.push([r, g, b, 255]);
        }

        let mut img = RgbaImage::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                img.put_pixel(x, y, Rgba([(x * 4) as u8, (y * 4) as u8, 128, 255]));
            }
        }

        let mut matcher = PaletteColorMatcher::new(&large_palette);
        let changed = remap_pixels_to_palette_with_matcher(
            &mut img,
            0,
            0,
            64,
            64,
            &mut matcher,
            PaletteDitherMode::Bayer4x4,
            16.0,
            None,
        );
        assert!(changed);

        // Verify each pixel now belongs to the palette
        for pixel in img.pixels() {
            assert!(large_palette.contains(&pixel.0));
        }
    }

    #[test]
    fn test_parse_palette_text_ignores_non_ascii_without_panic() {
        let parsed = parse_palette_text("#код\n#aééa\n#ff0000\n");
        assert_eq!(parsed, vec![[255, 0, 0, 255]]);
    }

    #[test]
    fn test_blue_noise_and_palette_swap_hashmap() {
        let mut seen = [false; 64];
        for row in BLUE_NOISE_8X8 {
            for val in row {
                let idx = (val * 64.0).round() as usize;
                assert!(idx < 64 && !seen[idx], "Duplicate/invalid value {}", val);
                seen[idx] = true;
            }
        }
        assert!(seen.iter().all(|&b| b));

        let mut img = RgbaImage::from_pixel(2, 1, Rgba([10, 20, 30, 255]));
        img.put_pixel(1, 0, Rgba([0, 0, 0, 0]));
        assert!(apply_palette_swap_to_atlas(
            &mut img,
            &[[10, 20, 30, 255]],
            &[[200, 100, 50, 255]]
        ));
        assert_eq!(*img.get_pixel(0, 0), Rgba([200, 100, 50, 255]));
        assert_eq!(*img.get_pixel(1, 0), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_palette_remove_duplicates_and_unused() {
        let mut colors = vec![
            [10, 20, 30, 255],
            [40, 50, 60, 255],
            [10, 20, 30, 255],
            [70, 80, 90, 255],
        ];
        assert_eq!(remove_duplicate_colors(&mut colors), 1);
        assert_eq!(
            colors,
            vec![[10, 20, 30, 255], [40, 50, 60, 255], [70, 80, 90, 255]]
        );

        let mut img = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 0]));
        img.put_pixel(0, 0, Rgba([40, 50, 60, 255]));
        assert_eq!(remove_unused_colors(&mut colors, &img), 2);
        assert_eq!(colors, vec![[40, 50, 60, 255]]);

        // Completely transparent canvas must still preserve one fallback slot
        let blank = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 0]));
        assert_eq!(remove_unused_colors(&mut colors, &blank), 0);
        assert_eq!(colors, vec![[40, 50, 60, 255]]);
    }

    #[test]
    fn test_format_palette_act() {
        let bytes = format_palette_act(&[[255, 128, 64, 255], [10, 20, 30, 255]]);
        assert_eq!(bytes.len(), 772);
        assert_eq!(&bytes[0..6], &[255, 128, 64, 10, 20, 30]);
        assert_eq!(&bytes[768..772], &[0, 2, 0xFF, 0xFF]);
    }
}
