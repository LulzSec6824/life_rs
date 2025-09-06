use rustlife::{
    Game, PerformanceMetrics, WINDOW_HEIGHT, WINDOW_WIDTH, draw_game, draw_gui, handle_input,
};

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("NIGGA's Game of Life")
        .build();

    let mut game = Game::default();
    let mut metrics = PerformanceMetrics::default();

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();
        metrics.start_frame();

        handle_input(&rl, &mut game.board);
        game.update(dt);

        let mut d = rl.begin_drawing(&thread);
        draw_game(&mut d, &game.board);
        draw_gui(&mut d, &mut game.board, &mut game.gui_state, &metrics);
        metrics.end_frame();
    }
}
