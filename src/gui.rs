use crate::{Board, WINDOW_HEIGHT, WINDOW_WIDTH};
use raylib::prelude::*;

pub struct GuiState {
    pub paused: bool,
    pub updates_per_second: f32,
    pub cell_density: f32,
}

impl GuiState {
    pub fn new() -> Self {
        Self {
            paused: true,
            updates_per_second: 10.0,
            cell_density: 0.15,
        }
    }
}

fn get_responsive_x(x: f32) -> f32 {
    (x / 1280.0) * (WINDOW_WIDTH as f32)
}

pub fn draw_and_update_gui(d: &mut RaylibDrawHandle, board: &mut Board, state: &mut GuiState) {
    let start_text: &str = if state.paused { "START" } else { "PAUSE" };
    if d.gui_button(
        Rectangle::new(
            get_responsive_x(450.0),
            (WINDOW_HEIGHT - 50) as f32,
            get_responsive_x(100.0),
            40.0,
        ),
        start_text,
    ) {
        state.paused = !state.paused;
    }
    if d.gui_button(
        Rectangle::new(
            get_responsive_x(570.0),
            (WINDOW_HEIGHT - 50) as f32,
            get_responsive_x(100.0),
            40.0,
        ),
        "NEXT",
    ) && state.paused
    {
        board.step();
    }
    if d.gui_button(
        Rectangle::new(
            get_responsive_x(690.0),
            (WINDOW_HEIGHT - 50) as f32,
            get_responsive_x(100.0),
            40.0,
        ),
        "CLEAR",
    ) {
        board.clear();
        state.paused = true;
    }
    d.gui_button(
        Rectangle::new(
            get_responsive_x(210.0),
            (WINDOW_HEIGHT - 50) as f32,
            get_responsive_x(140.0),
            40.0,
        ),
        "EXPLANATION",
    );

    d.gui_panel(
        Rectangle::new(
            get_responsive_x(1010.0),
            550.0,
            get_responsive_x(300.0),
            180.0,
        ),
        "",
    );
    let ups_label = format!("{:.0} UPS", state.updates_per_second);
    d.gui_slider(
        Rectangle::new(
            get_responsive_x(1070.0),
            570.0,
            get_responsive_x(160.0),
            20.0,
        ),
        "Speed",
        ups_label.as_str(),
        &mut state.updates_per_second,
        1.0,
        60.0,
    );
    let density_label = format!("{:.2}", state.cell_density);
    d.gui_slider(
        Rectangle::new(
            get_responsive_x(1070.0),
            610.0,
            get_responsive_x(160.0),
            20.0,
        ),
        "#",
        density_label.as_str(),
        &mut state.cell_density,
        0.05,
        0.95,
    );
    if d.gui_button(
        Rectangle::new(
            get_responsive_x(1070.0),
            650.0,
            get_responsive_x(160.0),
            30.0,
        ),
        "Randomize",
    ) {
        board.randomize(state.cell_density);
        state.paused = true;
    }

    let gen_text = format!("Gen: {}", board.generation);
    d.gui_label(
        Rectangle::new(
            get_responsive_x(1070.0),
            700.0,
            get_responsive_x(160.0),
            20.0,
        ),
        gen_text.as_str(),
    );
}
