use crate::model::metadata::ProjectMetadata;
use image::RgbaImage;

pub const MAX_HISTORY_DEPTH: usize = 100;
const MAX_HISTORY_BYTES: usize = 128 * 1024 * 1024;

fn snapshot_bytes(snapshot: &HistorySnapshot) -> usize {
    let mut bytes = snapshot.atlas_rgba.as_raw().len();
    for layer in &snapshot.metadata.layers {
        if let Some(ref img) = layer.layer_rgba {
            bytes = bytes.saturating_add(img.as_raw().len());
        }
    }
    bytes
}

fn max_depth_for_resolution(w: u32, h: u32, layer_count: usize) -> usize {
    let layers = layer_count.max(1) as u64;
    let pixels = (w as u64) * (h as u64) * layers;
    if pixels <= 256 * 256 {
        MAX_HISTORY_DEPTH
    } else if pixels <= 512 * 512 {
        60
    } else if pixels <= 1024 * 1024 {
        30
    } else {
        15
    }
}

#[derive(Clone)]
pub struct HistorySnapshot {
    pub atlas_rgba: RgbaImage,
    pub metadata: ProjectMetadata,
    pub active_frame: usize,
}

use std::collections::VecDeque;

#[derive(Default)]
pub struct HistoryStack {
    undo_stack: VecDeque<HistorySnapshot>,
    redo_stack: VecDeque<HistorySnapshot>,
}

impl HistoryStack {
    pub fn new() -> Self {
        Self::default()
    }

    fn enforce_memory_budget(&mut self) {
        let mut total_bytes: usize = self
            .undo_stack
            .iter()
            .chain(self.redo_stack.iter())
            .map(snapshot_bytes)
            .fold(0usize, usize::saturating_add);
        while total_bytes > MAX_HISTORY_BYTES && (self.undo_stack.len() + self.redo_stack.len()) > 1
        {
            if let Some(evicted) = self.redo_stack.pop_front() {
                total_bytes = total_bytes.saturating_sub(snapshot_bytes(&evicted));
            } else if let Some(evicted) = self.undo_stack.pop_front() {
                total_bytes = total_bytes.saturating_sub(snapshot_bytes(&evicted));
            } else {
                break;
            }
        }
    }

    pub fn push(&mut self, snapshot: HistorySnapshot) {
        let max_depth = max_depth_for_resolution(
            snapshot.atlas_rgba.width(),
            snapshot.atlas_rgba.height(),
            snapshot.metadata.layers.len(),
        );
        while self.undo_stack.len() >= max_depth {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(snapshot);
        self.redo_stack.clear();
        self.enforce_memory_budget();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self, current: HistorySnapshot) -> Option<HistorySnapshot> {
        let prev = self.undo_stack.pop_back()?;
        let max_depth = max_depth_for_resolution(
            current.atlas_rgba.width(),
            current.atlas_rgba.height(),
            current.metadata.layers.len(),
        );
        while self.redo_stack.len() >= max_depth {
            self.redo_stack.pop_front();
        }
        self.redo_stack.push_back(current);
        self.enforce_memory_budget();
        Some(prev)
    }

    pub fn redo(&mut self, current: HistorySnapshot) -> Option<HistorySnapshot> {
        let next = self.redo_stack.pop_back()?;
        let max_depth = max_depth_for_resolution(
            current.atlas_rgba.width(),
            current.atlas_rgba.height(),
            current.metadata.layers.len(),
        );
        while self.undo_stack.len() >= max_depth {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(current);
        self.enforce_memory_budget();
        Some(next)
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}
