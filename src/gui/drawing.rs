use crate::{
    Board, CELL_SIZE, GuiState, WINDOW_HEIGHT, WINDOW_WIDTH, draw_controls, func::metrics,
    gui::sliders,
};
use raylib::prelude::{Color, RaylibDraw, RaylibDrawHandle, Rectangle, Vector2};

pub fn draw_grid(d: &mut RaylibDrawHandle, board: &Board) {
    let grid_height = WINDOW_HEIGHT - 120;

    for x in 0..=board.width {
        d.draw_line(
            x as i32 * CELL_SIZE,
            60,
            x as i32 * CELL_SIZE,
            60 + grid_height,
            Color::LIGHTGRAY,
        );
    }

    for y in 0..=board.height {
        d.draw_line(
            0,
            60 + y as i32 * CELL_SIZE,
            WINDOW_WIDTH,
            60 + y as i32 * CELL_SIZE,
            Color::LIGHTGRAY,
        );
    }
}

pub fn draw_cells(d: &mut RaylibDrawHandle, board: &Board) {
    for y in 0..board.height {
        for x in 0..board.width {
            if board.get(x, y) {
                d.draw_rectangle(
                    (x as i32) * CELL_SIZE,
                    60 + (y as i32) * CELL_SIZE,
                    CELL_SIZE,
                    CELL_SIZE,
                    Color::YELLOW,
                );
            }
        }
    }
}

pub fn draw_header(d: &mut RaylibDrawHandle, state: &GuiState) {
    d.draw_rectangle(0, 0, WINDOW_WIDTH, 60, Color::new(60, 90, 140, 255));
    d.draw_text_ex(
        &state.font,
        "Conway's Game of Life",
        Vector2::new(20.0, 15.0),
        30.0,
        0.0,
        Color::WHITE,
    );
}

pub fn draw_footer(d: &mut RaylibDrawHandle) {
    d.draw_rectangle(0, WINDOW_HEIGHT - 60, WINDOW_WIDTH, 60, Color::DARKGRAY);
}

pub fn draw_game(d: &mut RaylibDrawHandle, board: &Board, state: &GuiState) {
    d.clear_background(Color::DARKGRAY);

    let grid_width = WINDOW_WIDTH;
    let grid_height = WINDOW_HEIGHT - 120;
    let grid_rect = Rectangle::new(0.0, 60.0, grid_width as f32, grid_height as f32);
    d.draw_rectangle_rec(grid_rect, Color::GRAY);

    draw_grid(d, board);
    draw_cells(d, board);
    draw_header(d, state);
    draw_footer(d);
}

pub fn draw_gui(
    d: &mut RaylibDrawHandle,
    board: &mut Board,
    state: &mut GuiState,
    metrics: &metrics::PerformanceMetrics,
) {
    sliders::draw_sliders(d, board, state);
    draw_controls(d, board, state);
    sliders::draw_metrics(d, metrics);
}
