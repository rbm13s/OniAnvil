use crate::tools::fill::color_matches;
use crate::tools::stroke::bresenham_line;
use image::RgbaImage;
use std::collections::{BTreeMap, HashSet, VecDeque};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SelectionMode {
    #[default]
    Replace,
    Add,
    Subtract,
    Intersect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectionModifyShape {
    #[default]
    Circle,
    Square,
    Diamond,
}

impl SelectionModifyShape {
    #[inline]
    pub fn contains_offset(&self, dx: i32, dy: i32, n: i32) -> bool {
        match self {
            Self::Circle => {
                if n == 1 {
                    dx.abs() + dy.abs() <= 1
                } else {
                    dx * dx + dy * dy <= n * n
                }
            }
            Self::Square => dx.abs() <= n && dy.abs() <= n,
            Self::Diamond => dx.abs() + dy.abs() <= n,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SelectionMask {
    /// Selected pixel coordinates `(x, y)` in local frame coordinates.
    pub pixels: HashSet<(i32, i32)>,
    /// Optional rectangular marquee bounds `(min_x, min_y, max_x, max_y)` in local frame coordinates.
    pub rect_bounds: Option<(i32, i32, i32, i32)>,
    /// Precomputed merged boundary segments `[x0, y0, x1, y1]` in pixel boundary coordinates.
    pub contour_segments: Vec<[i32; 4]>,
}

impl SelectionMask {
    pub fn clear(&mut self) {
        self.pixels.clear();
        self.rect_bounds = None;
        self.contour_segments.clear();
    }

    pub fn set_pixels(&mut self, pixels: HashSet<(i32, i32)>) {
        self.pixels = pixels;
        self.update_rect_bounds_from_pixels();
    }

    /// Selects all non-transparent pixels within the frame region.
    pub fn select_opaque_pixels(
        &mut self,
        atlas_rgba: &RgbaImage,
        origin_x: u32,
        origin_y: u32,
        w: u32,
        h: u32,
    ) {
        self.pixels.clear();
        let aw = atlas_rgba.width();
        let ah = atlas_rgba.height();
        for y in 0..h {
            let ay = origin_y + y;
            if ay >= ah {
                break;
            }
            for x in 0..w {
                let ax = origin_x + x;
                if ax >= aw {
                    break;
                }
                if atlas_rgba.get_pixel(ax, ay)[3] > 0 {
                    self.pixels.insert((x as i32, y as i32));
                }
            }
        }
        self.update_rect_bounds_from_pixels();
    }

    /// Selects all pixels in the frame region matching `target` within `tolerance`.
    #[allow(clippy::too_many_arguments)]
    pub fn select_by_color(
        &mut self,
        atlas_rgba: &RgbaImage,
        origin_x: u32,
        origin_y: u32,
        w: u32,
        h: u32,
        target: [u8; 4],
        tolerance: u8,
    ) {
        self.pixels.clear();
        let aw = atlas_rgba.width();
        let ah = atlas_rgba.height();
        for y in 0..h {
            let ay = origin_y + y;
            if ay >= ah {
                break;
            }
            for x in 0..w {
                let ax = origin_x + x;
                if ax >= aw {
                    break;
                }
                if color_matches(atlas_rgba.get_pixel(ax, ay).0, target, tolerance) {
                    self.pixels.insert((x as i32, y as i32));
                }
            }
        }
        self.update_rect_bounds_from_pixels();
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    pub fn bounding_box(&self) -> (i32, i32, i32, i32) {
        if self.pixels.is_empty() {
            return (0, 0, 0, 0);
        }
        let min_x = self.pixels.iter().map(|p| p.0).min().unwrap_or(0);
        let max_x = self.pixels.iter().map(|p| p.0).max().unwrap_or(0);
        let min_y = self.pixels.iter().map(|p| p.1).min().unwrap_or(0);
        let max_y = self.pixels.iter().map(|p| p.1).max().unwrap_or(0);
        (min_x, min_y, max_x, max_y)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        if self.pixels.is_empty() {
            true
        } else {
            self.pixels.contains(&(x, y))
        }
    }

    pub fn set_rect(&mut self, p0: (i32, i32), p1: (i32, i32), max_w: u32, max_h: u32) {
        self.pixels.clear();
        let min_x = p0.0.min(p1.0).max(0);
        let max_x = p0.0.max(p1.0).min(max_w as i32 - 1);
        let min_y = p0.1.min(p1.1).max(0);
        let max_y = p0.1.max(p1.1).min(max_h as i32 - 1);

        if min_x <= max_x && min_y <= max_y {
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    self.pixels.insert((x, y));
                }
            }
            self.rect_bounds = Some((min_x, min_y, max_x, max_y));
            self.contour_segments = vec![
                [min_x, min_y, max_x + 1, min_y],
                [max_x + 1, min_y, max_x + 1, max_y + 1],
                [min_x, max_y + 1, max_x + 1, max_y + 1],
                [min_x, min_y, min_x, max_y + 1],
            ];
        } else {
            self.rect_bounds = None;
            self.contour_segments.clear();
        }
    }

    pub fn modify_rect(
        &mut self,
        p0: (i32, i32),
        p1: (i32, i32),
        max_w: u32,
        max_h: u32,
        mode: SelectionMode,
    ) {
        let min_x = p0.0.min(p1.0).max(0);
        let max_x = p0.0.max(p1.0).min(max_w as i32 - 1);
        let min_y = p0.1.min(p1.1).max(0);
        let max_y = p0.1.max(p1.1).min(max_h as i32 - 1);

        if min_x > max_x || min_y > max_y {
            if matches!(mode, SelectionMode::Replace | SelectionMode::Intersect) {
                self.clear();
            }
            return;
        }

        match mode {
            SelectionMode::Replace => {
                self.set_rect(p0, p1, max_w, max_h);
            }
            SelectionMode::Add => {
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        self.pixels.insert((x, y));
                    }
                }
                self.update_rect_bounds_from_pixels();
            }
            SelectionMode::Subtract => {
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        self.pixels.remove(&(x, y));
                    }
                }
                self.update_rect_bounds_from_pixels();
            }
            SelectionMode::Intersect => {
                self.pixels.retain(|(x, y)| {
                    *x >= min_x && *x <= max_x && *y >= min_y && *y <= max_y
                });
                self.update_rect_bounds_from_pixels();
            }
        }
    }

    pub fn select_all(&mut self, max_w: u32, max_h: u32) {
        self.set_rect(
            (0, 0),
            (max_w.saturating_sub(1) as i32, max_h.saturating_sub(1) as i32),
            max_w,
            max_h,
        );
    }

    pub fn invert(&mut self, max_w: u32, max_h: u32) {
        let mut new_pixels = HashSet::new();
        for y in 0..(max_h as i32) {
            for x in 0..(max_w as i32) {
                if !self.pixels.contains(&(x, y)) {
                    new_pixels.insert((x, y));
                }
            }
        }
        self.pixels = new_pixels;
        self.update_rect_bounds_from_pixels();
    }

    fn clip_segment_to_rect(
        p0: (i32, i32),
        p1: (i32, i32),
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
    ) -> Option<((i32, i32), (i32, i32))> {
        let x0 = p0.0 as f64;
        let y0 = p0.1 as f64;
        let x1 = p1.0 as f64;
        let y1 = p1.1 as f64;
        let dx = x1 - x0;
        let dy = y1 - y0;

        let mut t0 = 0.0_f64;
        let mut t1 = 1.0_f64;
        let checks = [
            (-dx, x0 - min_x),
            (dx, max_x - x0),
            (-dy, y0 - min_y),
            (dy, max_y - y0),
        ];
        for (p, q) in checks {
            if p == 0.0 {
                if q < 0.0 {
                    return None;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    if r > t1 {
                        return None;
                    }
                    t0 = t0.max(r);
                } else {
                    if r < t0 {
                        return None;
                    }
                    t1 = t1.min(r);
                }
            }
        }
        let cx0 = (x0 + t0 * dx).round() as i32;
        let cy0 = (y0 + t0 * dy).round() as i32;
        let cx1 = (x0 + t1 * dx).round() as i32;
        let cy1 = (y0 + t1 * dy).round() as i32;
        Some(((cx0, cy0), (cx1, cy1)))
    }

    pub fn rasterize_polygon(polygon: &[(i32, i32)], max_w: u32, max_h: u32) -> HashSet<(i32, i32)> {
        let mut pixels = HashSet::new();
        if polygon.is_empty() {
            return pixels;
        }

        let iw = max_w.max(1) as i32;
        let ih = max_h.max(1) as i32;

        if polygon.len() < 3 {
            for &(px, py) in polygon {
                if px >= 0 && px < iw && py >= 0 && py < ih {
                    pixels.insert((px, py));
                }
            }
            return pixels;
        }

        let n = polygon.len();
        // Rasterize frame-clipped boundary segments first so degenerate/thin spans still include edges.
        for i in 0..n {
            let p0 = polygon[i];
            let p1 = polygon[(i + 1) % n];
            if let Some((cp0, cp1)) =
                Self::clip_segment_to_rect(p0, p1, -1.0, -1.0, iw as f64, ih as f64)
            {
                for (bx, by) in bresenham_line(cp0, cp1) {
                    if bx >= 0 && bx < iw && by >= 0 && by < ih {
                        pixels.insert((bx, by));
                    }
                }
            }
        }

        // Scanline non-zero winding fill strictly over frame rows 0..ih (never allocates outside frame bounds).
        // Non-zero winding keeps self-intersecting / overlapping loops solid without punching holes.
        let mut intersections: Vec<(f64, i32)> = Vec::with_capacity(n);
        for y in 0..ih {
            let sy = y as f64 + 0.5;
            intersections.clear();
            for i in 0..n {
                let (x0, y0) = polygon[i];
                let (x1, y1) = polygon[(i + 1) % n];
                let y0f = y0 as f64;
                let y1f = y1 as f64;
                if (y0f > sy) != (y1f > sy) {
                    let ix = x0 as f64 + (sy - y0f) * (x1 as f64 - x0 as f64) / (y1f - y0f);
                    let dir = if y1 > y0 { 1 } else { -1 };
                    intersections.push((ix, dir));
                }
            }
            intersections.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0i32;
            for pair in intersections.windows(2) {
                winding += pair[0].1;
                if winding != 0 {
                    let start_x = ((pair[0].0 - 0.5).ceil() as i32).max(0);
                    let end_x = ((pair[1].0 - 0.5).floor() as i32).min(iw - 1);
                    for x in start_x..=end_x {
                        pixels.insert((x, y));
                    }
                }
            }
        }

        pixels
    }

    pub fn set_polygon(&mut self, polygon: &[(i32, i32)], max_w: u32, max_h: u32) {
        self.modify_polygon(polygon, max_w, max_h, SelectionMode::Replace);
    }

    pub fn modify_polygon(
        &mut self,
        polygon: &[(i32, i32)],
        max_w: u32,
        max_h: u32,
        mode: SelectionMode,
    ) {
        if polygon.is_empty() {
            if matches!(mode, SelectionMode::Replace | SelectionMode::Intersect) {
                self.clear();
            }
            return;
        }

        let poly_pixels = Self::rasterize_polygon(polygon, max_w, max_h);

        match mode {
            SelectionMode::Replace => {
                self.pixels = poly_pixels;
                self.update_rect_bounds_from_pixels();
            }
            SelectionMode::Add => {
                for p in poly_pixels {
                    self.pixels.insert(p);
                }
                self.update_rect_bounds_from_pixels();
            }
            SelectionMode::Subtract => {
                for p in poly_pixels {
                    self.pixels.remove(&p);
                }
                self.update_rect_bounds_from_pixels();
            }
            SelectionMode::Intersect => {
                self.pixels.retain(|p| poly_pixels.contains(p));
                self.update_rect_bounds_from_pixels();
            }
        }
    }
    pub fn translate(&mut self, dx: i32, dy: i32, max_w: u32, max_h: u32, wrap_around: bool) {
        let iw = max_w.max(1) as i32;
        let ih = max_h.max(1) as i32;
        let mut new_pixels = HashSet::new();
        for &(x, y) in &self.pixels {
            let nx = if wrap_around {
                (x + dx).rem_euclid(iw)
            } else {
                x + dx
            };
            let ny = if wrap_around {
                (y + dy).rem_euclid(ih)
            } else {
                y + dy
            };
            if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
                new_pixels.insert((nx, ny));
            }
        }
        self.pixels = new_pixels;
        self.update_rect_bounds_from_pixels();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn select_magic_wand(
        &mut self,
        atlas_rgba: &RgbaImage,
        origin_x: u32,
        origin_y: u32,
        region_w: u32,
        region_h: u32,
        start_x: i32,
        start_y: i32,
        global_match: bool,
        tolerance: u8,
        mode: SelectionMode,
    ) {
        let mut matched = HashSet::new();
        if start_x >= 0
            && start_y >= 0
            && (start_x as u32) < region_w
            && (start_y as u32) < region_h
        {
            let ax0 = origin_x + start_x as u32;
            let ay0 = origin_y + start_y as u32;
            if ax0 < atlas_rgba.width() && ay0 < atlas_rgba.height() {
                let target = *atlas_rgba.get_pixel(ax0, ay0);

                if global_match {
                    for y in 0..(region_h as i32) {
                        for x in 0..(region_w as i32) {
                            let px = origin_x + x as u32;
                            let py = origin_y + y as u32;
                            if px < atlas_rgba.width()
                                && py < atlas_rgba.height()
                                && color_matches(
                                    atlas_rgba.get_pixel(px, py).0,
                                    target.0,
                                    tolerance,
                                )
                            {
                                matched.insert((x, y));
                            }
                        }
                    }
                } else {
                    let w = region_w as usize;
                    let h = region_h as usize;
                    let mut visited = vec![false; w * h];
                    let mut queue = VecDeque::new();

                    visited[(start_y as usize) * w + (start_x as usize)] = true;
                    queue.push_back((start_x, start_y));
                    matched.insert((start_x, start_y));

                    while let Some((cx, cy)) = queue.pop_front() {
                        for (nx, ny) in [(cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)]
                        {
                            if nx >= 0
                                && ny >= 0
                                && (nx as u32) < region_w
                                && (ny as u32) < region_h
                            {
                                let idx = (ny as usize) * w + (nx as usize);
                                if !visited[idx] {
                                    let px = origin_x + nx as u32;
                                    let py = origin_y + ny as u32;
                                    if px < atlas_rgba.width()
                                        && py < atlas_rgba.height()
                                        && color_matches(
                                            atlas_rgba.get_pixel(px, py).0,
                                            target.0,
                                            tolerance,
                                        )
                                    {
                                        visited[idx] = true;
                                        matched.insert((nx, ny));
                                        queue.push_back((nx, ny));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        match mode {
            SelectionMode::Replace => self.pixels = matched,
            SelectionMode::Add => self.pixels.extend(matched),
            SelectionMode::Subtract => {
                for p in matched {
                    self.pixels.remove(&p);
                }
            }
            SelectionMode::Intersect => {
                self.pixels.retain(|p| matched.contains(p));
            }
        }
        self.update_rect_bounds_from_pixels();
    }

    pub fn update_rect_bounds_from_pixels(&mut self) {
        if self.pixels.is_empty() {
            self.rect_bounds = None;
            self.contour_segments.clear();
            return;
        }

        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        for &(x, y) in &self.pixels {
            if x < min_x {
                min_x = x;
            }
            if x > max_x {
                max_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if y > max_y {
                max_y = y;
            }
        }
        self.rect_bounds = Some((min_x, min_y, max_x, max_y));

        // Fast-path: pure solid rectangle has exactly 4 outer boundary segments
        let expected_count = ((max_x - min_x + 1).max(0) as usize)
            .saturating_mul((max_y - min_y + 1).max(0) as usize);
        if expected_count == self.pixels.len() {
            self.contour_segments = vec![
                [min_x, min_y, max_x + 1, min_y],
                [max_x + 1, min_y, max_x + 1, max_y + 1],
                [min_x, max_y + 1, max_x + 1, max_y + 1],
                [min_x, min_y, min_x, max_y + 1],
            ];
            return;
        }

        // Generalized path: merge collinear pixel edges into continuous line segments
        let mut h_edges: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
        let mut v_edges: BTreeMap<i32, Vec<i32>> = BTreeMap::new();

        for &(x, y) in &self.pixels {
            if !self.pixels.contains(&(x, y - 1)) {
                h_edges.entry(y).or_default().push(x);
            }
            if !self.pixels.contains(&(x, y + 1)) {
                h_edges.entry(y + 1).or_default().push(x);
            }
            if !self.pixels.contains(&(x - 1, y)) {
                v_edges.entry(x).or_default().push(y);
            }
            if !self.pixels.contains(&(x + 1, y)) {
                v_edges.entry(x + 1).or_default().push(y);
            }
        }

        self.contour_segments.clear();

        for (y, mut xs) in h_edges {
            xs.sort_unstable();
            let mut i = 0;
            while i < xs.len() {
                let start_x = xs[i];
                let mut end_x = start_x + 1;
                while i + 1 < xs.len() && xs[i + 1] == end_x {
                    end_x += 1;
                    i += 1;
                }
                self.contour_segments.push([start_x, y, end_x, y]);
                i += 1;
            }
        }

        for (x, mut ys) in v_edges {
            ys.sort_unstable();
            let mut i = 0;
            while i < ys.len() {
                let start_y = ys[i];
                let mut end_y = start_y + 1;
                while i + 1 < ys.len() && ys[i + 1] == end_y {
                    end_y += 1;
                    i += 1;
                }
                self.contour_segments.push([x, start_y, x, end_y]);
                i += 1;
            }
        }
    }

    /// Expands the current selection outwards by `n` pixels using the specified geometric structuring element.
    pub fn expand(&mut self, n: i32, shape: SelectionModifyShape, max_w: u32, max_h: u32) {
        if n <= 0 || self.pixels.is_empty() {
            return;
        }
        let iw = max_w.max(1) as i32;
        let ih = max_h.max(1) as i32;
        let mut expanded = self.pixels.clone();
        for &(x, y) in &self.pixels {
            if n == 1 {
                let is_interior = self.pixels.contains(&(x - 1, y))
                    && self.pixels.contains(&(x + 1, y))
                    && self.pixels.contains(&(x, y - 1))
                    && self.pixels.contains(&(x, y + 1));
                if is_interior {
                    continue;
                }
            }
            for dy in -n..=n {
                for dx in -n..=n {
                    if shape.contains_offset(dx, dy, n) {
                        let nx = x + dx;
                        let ny = y + dy;
                        if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
                            expanded.insert((nx, ny));
                        }
                    }
                }
            }
        }
        self.pixels = expanded;
        self.update_rect_bounds_from_pixels();
    }

    /// Contracts the current selection inwards by `n` pixels using the specified geometric structuring element.
    pub fn contract(&mut self, n: i32, shape: SelectionModifyShape) {
        if n <= 0 || self.pixels.is_empty() {
            return;
        }
        let mut contracted = HashSet::new();
        for &(x, y) in &self.pixels {
            let mut keep = true;
            for dy in -n..=n {
                for dx in -n..=n {
                    if shape.contains_offset(dx, dy, n) && !self.pixels.contains(&(x + dx, y + dy)) {
                        keep = false;
                        break;
                    }
                }
                if !keep {
                    break;
                }
            }
            if keep {
                contracted.insert((x, y));
            }
        }
        self.pixels = contracted;
        self.update_rect_bounds_from_pixels();
    }

    /// Transforms the selection into an inner border contour of thickness `n` pixels.
    pub fn border(&mut self, n: i32, shape: SelectionModifyShape) {
        if n <= 0 || self.pixels.is_empty() {
            return;
        }
        let mut inner_rim = HashSet::new();
        for &(x, y) in &self.pixels {
            let mut touches_outside = false;
            for dy in -n..=n {
                for dx in -n..=n {
                    if shape.contains_offset(dx, dy, n) && !self.pixels.contains(&(x + dx, y + dy)) {
                        touches_outside = true;
                        break;
                    }
                }
                if touches_outside {
                    break;
                }
            }
            if touches_outside {
                inner_rim.insert((x, y));
            }
        }
        self.pixels = inner_rim;
        self.update_rect_bounds_from_pixels();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_select_all_and_invert() {
        let mut mask = SelectionMask::default();
        mask.select_all(4, 4);
        assert_eq!(mask.pixels.len(), 16);
        assert!(mask.contains(0, 0));
        assert!(mask.contains(3, 3));

        // Inverting a full selection produces an empty set of pixels
        mask.invert(4, 4);
        assert!(mask.pixels.is_empty());

        // Inverting empty selection selects all 16
        mask.invert(4, 4);
        assert_eq!(mask.pixels.len(), 16);
    }

    #[test]
    fn test_selection_translate() {
        let mut mask = SelectionMask::default();
        mask.set_rect((1, 1), (2, 2), 4, 4);
        assert_eq!(mask.pixels.len(), 4);

        mask.translate(1, 0, 4, 4, false);
        assert!(mask.contains(2, 1));
        assert!(mask.contains(3, 2));
        assert!(!mask.contains(1, 1));
    }

    #[test]
    fn test_selection_polygon() {
        let mut mask = SelectionMask::default();
        let tri = vec![(0, 0), (10, 0), (5, 10)];
        mask.set_polygon(&tri, 32, 32);

        assert!(mask.contains(0, 0));
        assert!(mask.contains(10, 0));
        assert!(mask.contains(5, 10));
        // Interior point
        assert!(mask.contains(5, 3));
        // Far outside point
        assert!(!mask.contains(20, 20));
    }

    #[test]
    fn test_selection_polygon_self_intersecting_loops() {
        let mut mask = SelectionMask::default();
        // A loop with self-intersection / internal loop
        let looped_poly = vec![
            (2, 2), (10, 2), (10, 10), (2, 10), // outer box
            (2, 2), (6, 6), (8, 6), (8, 8), (6, 8), (6, 6), // internal coil/loop
            (2, 2),
        ];
        mask.set_polygon(&looped_poly, 16, 16);

        // Center of outer box
        assert!(mask.contains(4, 4));
        // Inside internal coil
        assert!(mask.contains(7, 7));
        // Outside
        assert!(!mask.contains(0, 0));
        assert!(!mask.contains(12, 12));
    }

    #[test]
    fn test_selection_expand_contract_border() {
        let mut mask = SelectionMask::default();
        // 3x3 square at (2, 2)..(4, 4)
        mask.set_rect((2, 2), (4, 4), 16, 16);
        assert_eq!(mask.pixels.len(), 9);

        // Border with Diamond, 1px: interior (3, 3) removed, 8 outer perimeter pixels remain
        let mut border_mask = mask.clone();
        border_mask.border(1, SelectionModifyShape::Diamond);
        assert_eq!(border_mask.pixels.len(), 8);
        assert!(!border_mask.contains(3, 3));
        assert!(border_mask.contains(2, 2));

        // Contract with Diamond, 1px: only the interior pixel (3, 3) survives
        let mut contract_mask = mask.clone();
        contract_mask.contract(1, SelectionModifyShape::Diamond);
        assert_eq!(contract_mask.pixels.len(), 1);
        assert!(contract_mask.contains(3, 3));

        // Expand with Square, 1px: 3x3 expands to 5x5 = 25 pixels
        let mut expand_mask = mask.clone();
        expand_mask.expand(1, SelectionModifyShape::Square, 16, 16);
        assert_eq!(expand_mask.pixels.len(), 25);
        assert!(expand_mask.contains(1, 1));
        assert!(expand_mask.contains(5, 5));
    }

    #[test]
    fn test_selection_modify_rect_replace() {
        let mut mask = SelectionMask::default();
        mask.set_rect((0, 0), (2, 2), 16, 16);
        assert_eq!(mask.pixels.len(), 9);

        mask.modify_rect((5, 5), (7, 7), 16, 16, SelectionMode::Replace);
        assert_eq!(mask.pixels.len(), 9);
        assert!(!mask.contains(0, 0));
        assert!(mask.contains(5, 5));
        assert!(mask.contains(7, 7));
        assert_eq!(mask.rect_bounds, Some((5, 5, 7, 7)));
    }

    #[test]
    fn test_selection_modify_rect_add() {
        let mut mask = SelectionMask::default();
        mask.set_rect((0, 0), (2, 2), 16, 16);
        assert_eq!(mask.pixels.len(), 9);

        // Add overlapping rect (2, 2)..(4, 4) (9 pixels, overlapping at (2, 2))
        mask.modify_rect((2, 2), (4, 4), 16, 16, SelectionMode::Add);
        assert_eq!(mask.pixels.len(), 17);
        assert!(mask.contains(0, 0));
        assert!(mask.contains(2, 2));
        assert!(mask.contains(4, 4));
        assert_eq!(mask.rect_bounds, Some((0, 0, 4, 4)));
    }

    #[test]
    fn test_selection_modify_rect_subtract() {
        let mut mask = SelectionMask::default();
        mask.set_rect((0, 0), (4, 4), 16, 16); // 5x5 = 25 pixels
        assert_eq!(mask.pixels.len(), 25);

        // Subtract center 3x3
        mask.modify_rect((1, 1), (3, 3), 16, 16, SelectionMode::Subtract);
        assert_eq!(mask.pixels.len(), 16);
        assert!(mask.contains(0, 0));
        assert!(mask.contains(4, 4));
        assert!(!mask.contains(1, 1));
        assert!(!mask.contains(2, 2));
        assert!(!mask.contains(3, 3));
    }

    #[test]
    fn test_selection_modify_rect_intersect() {
        let mut mask = SelectionMask::default();
        mask.set_rect((0, 0), (3, 3), 16, 16); // 4x4 = 16 pixels
        assert_eq!(mask.pixels.len(), 16);

        // Intersect with (2, 2)..(5, 5) -> overlap is (2, 2)..(3, 3) = 4 pixels
        mask.modify_rect((2, 2), (5, 5), 16, 16, SelectionMode::Intersect);
        assert_eq!(mask.pixels.len(), 4);
        assert!(mask.contains(2, 2));
        assert!(mask.contains(2, 3));
        assert!(mask.contains(3, 2));
        assert!(mask.contains(3, 3));
        assert!(!mask.contains(0, 0));
        assert_eq!(mask.rect_bounds, Some((2, 2, 3, 3)));
    }

    #[test]
    fn test_selection_modify_rect_intersect_disjoint() {
        let mut mask = SelectionMask::default();
        mask.set_rect((0, 0), (1, 1), 16, 16);

        mask.modify_rect((5, 5), (6, 6), 16, 16, SelectionMode::Intersect);
        assert!(mask.is_empty());
        assert_eq!(mask.rect_bounds, None);
    }

    #[test]
    fn test_selection_modify_polygon_add_subtract_intersect() {
        let mut mask = SelectionMask::default();
        mask.set_rect((0, 0), (3, 3), 16, 16); // 16 pixels
        assert_eq!(mask.pixels.len(), 16);

        // Add a triangle polygon (3, 3)..(6, 3)..(3, 6)
        let tri = vec![(3, 3), (6, 3), (3, 6)];
        mask.modify_polygon(&tri, 16, 16, SelectionMode::Add);
        assert!(mask.contains(0, 0));
        assert!(mask.contains(3, 3));
        assert!(mask.contains(5, 3));
        assert!(mask.contains(3, 5));

        // Subtract the original rect (0, 0)..(2, 2)
        let box_poly = vec![(0, 0), (2, 0), (2, 2), (0, 2)];
        mask.modify_polygon(&box_poly, 16, 16, SelectionMode::Subtract);
        assert!(!mask.contains(0, 0));
        assert!(!mask.contains(1, 1));
        assert!(mask.contains(3, 3));

        // Intersect with bounding area around (3, 3)
        let inter_poly = vec![(3, 3), (4, 3), (4, 4), (3, 4)];
        mask.modify_polygon(&inter_poly, 16, 16, SelectionMode::Intersect);
        assert!(mask.contains(3, 3));
        assert!(!mask.contains(5, 3));
    }

    #[test]
    fn test_selection_modify_rect_subtract_all() {
        let mut mask = SelectionMask::default();
        mask.set_rect((2, 2), (3, 3), 16, 16);

        mask.modify_rect((0, 0), (10, 10), 16, 16, SelectionMode::Subtract);
        assert!(mask.is_empty());
        assert_eq!(mask.rect_bounds, None);
    }

    #[test]
    fn test_lasso_far_out_of_bounds_and_magic_wand_modes() {
        // Huge far-out-of-bounds lasso must still select inside frame
        let huge = vec![(-50000, -50000), (50000, -50000), (50000, 50000), (-50000, 50000)];
        let pts = SelectionMask::rasterize_polygon(&huge, 8, 8);
        assert_eq!(pts.len(), 64);

        let mut img = RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 0, 0]));
        img.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        img.put_pixel(2, 2, image::Rgba([0, 255, 0, 255]));
        let mut mask = SelectionMask::default();
        mask.select_magic_wand(&img, 0, 0, 4, 4, 0, 0, false, 0, SelectionMode::Replace);
        assert!(mask.contains(0, 0));
        mask.select_magic_wand(&img, 0, 0, 4, 4, 2, 2, false, 0, SelectionMode::Add);
        assert!(mask.contains(0, 0) && mask.contains(2, 2));
        mask.select_magic_wand(&img, 0, 0, 4, 4, 0, 0, false, 0, SelectionMode::Subtract);
        assert!(!mask.contains(0, 0) && mask.contains(2, 2));
    }

    #[test]
    fn test_select_opaque_pixels_and_select_by_color() {
        let mut img = RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 0, 0]));
        img.put_pixel(1, 1, image::Rgba([255, 0, 0, 255]));
        img.put_pixel(2, 2, image::Rgba([0, 255, 0, 255]));

        let mut mask = SelectionMask::default();
        mask.select_opaque_pixels(&img, 0, 0, 4, 4);
        assert_eq!(mask.pixels.len(), 2);
        assert!(mask.contains(1, 1));
        assert!(mask.contains(2, 2));

        mask.select_by_color(&img, 0, 0, 4, 4, [255, 0, 0, 255], 0);
        assert_eq!(mask.pixels.len(), 1);
        assert!(mask.contains(1, 1));
        assert!(!mask.contains(2, 2));
    }
}
