use crate::{
    Board, WINDOW_HEIGHT,
    gui::{state::GuiState, widgets::get_responsive_x},
};
use raylib::{
    color::Color,
    prelude::{RaylibDraw as _, RaylibDrawHandle, Rectangle},
    rgui::RaylibDrawGui,
};

pub fn draw_sliders(d: &mut RaylibDrawHandle, board: &mut Board, state: &mut GuiState) {
    d.gui_panel(
        Rectangle::new(
            get_responsive_x(1010.0),
            550.0,
            crate::gui::widgets::get_responsive_x(300.0),
            180.0,
        ),
        "",
    );
    let ups_label = format!("{:.0} UPS", state.updates_per_second);

    d.gui_slider_bar(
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
    d.draw_text(
        gen_text.as_str(),
        920,
        WINDOW_HEIGHT - 110,
        10,
        Color::BLACK,
    )
}
