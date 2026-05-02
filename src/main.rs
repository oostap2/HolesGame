use crate::game::*;
use macroquad::prelude::*;

mod game;

fn set_world_camera(world_width: f32, world_height: f32) {
    let w = screen_width();
    let h = screen_height();

    let scale = f32::min(w / world_width, h / world_height);

    let camera = Camera2D {
        zoom: vec2(
            2.0 / world_width * (scale * world_width / w),
            2.0 / world_height * (scale * world_height / h),
        ),
        target: vec2(world_width / 2.0, world_height / 2.0),
        ..Default::default()
    };

    set_camera(&camera);
}

#[macroquad::main("Holes")]
async fn main() {
    let world_width = 1500.0;
    let world_height = world_width * (9.0 / 16.0); // 16:9

    let mut game = Game::new(world_width, world_height, None);
    // let mut demo = Demo::new(world_width, world_height);

    loop {
        set_world_camera(world_width, world_height);
        clear_background(DARKGRAY);
        draw_rectangle(0.0, 0.0, world_width, world_height, LIGHTGRAY);

        if is_key_down(KeyCode::R) || game.reset() {
            game = Game::new(world_width, world_height, game.best_time);
            // demo = Demo::new(world_width, world_height);
        }
        let dt = get_frame_time();
        game.frame_update(dt);
        // demo.frame_update(dt);

        next_frame().await
    }
}
