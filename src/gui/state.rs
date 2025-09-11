use raylib::prelude::{Font, RaylibHandle, RaylibThread};

pub struct GuiState {
    pub paused: bool,
    pub updates_per_second: f32,
    pub cell_density: f32,
    pub font: Font,
}

use crate::func::resimport;

impl Default for GuiState {
    fn default() -> Self {
        panic!(
            "GuiState requires a RaylibHandle and RaylibThread to initialize the font. Use GuiState::new() instead."
        );
    }
}

impl GuiState {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        Self {
            paused: true,
            updates_per_second: 10.0,
            cell_density: 0.15,
            font: resimport::load_embedded_font(rl, thread),
        }
    }
}
