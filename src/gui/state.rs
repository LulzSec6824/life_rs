pub struct GuiState {
    pub paused: bool,
    pub updates_per_second: f32,
    pub cell_density: f32,
}

impl Default for GuiState {
    fn default() -> Self {
        Self {
            paused: true,
            updates_per_second: 10.0,
            cell_density: 0.15,
        }
    }
}
