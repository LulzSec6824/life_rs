use ::game::*;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("NIGGA's Game of Life")
        .build();

    let mut game = Game::default();

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        handle_input(&rl, &mut game.board);
        game.update(dt);

        let mut d = rl.begin_drawing(&thread);
        draw_game(&mut d, &game.board);
        draw_gui(&mut d, &mut game.board, &mut game.gui_state);
    }
}
