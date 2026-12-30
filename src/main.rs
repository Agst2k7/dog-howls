use raylib::{ffi::{CSSPalette, RaylibPalette}, prelude::*};

fn move_player(rl: &RaylibHandle, speed: &f32) -> Vector2 {
    let mut direction = Vector2 {x: 0.0, y: 0.0};

    direction.x = 0.0;
    direction.y = 0.0;

    if rl.is_key_down(KeyboardKey::KEY_SPACE) {
        direction.y = 1.0;
    }
    if rl.is_key_down(KeyboardKey::KEY_A) {
        direction.x = -1.0;
    }
    if rl.is_key_down(KeyboardKey::KEY_S) {
        direction.y = -1.0;
    }
    if rl.is_key_down(KeyboardKey::KEY_D) {
        direction.x = 1.0;
    }

    if direction.length() > 0.0 { direction = direction.normalize(); }
    
    direction.x *= *speed;
    direction.y *= *speed;

    return direction;
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("dog-howls")
        .build();

    //-------------------
    // VARIABLES
    //-------------------

    let mut player_pos = Vector2 {x: 640.0, y: 360.0};
    let player_spd = 500.0;

    let ground_pos = Vector2 {x: 0.0, y:700.0};

    //-------------------
    // MAIN LOOP
    //-------------------

    while !rl.window_should_close() {

        rl.set_target_fps(60);

        let delta_time = rl.get_frame_time();

        // MOV
        
        let normalized = move_player(&rl, &player_spd);

        
        if player_pos.y < 700.0 {
            player_pos.y += 10.0;
            player_pos.y -= normalized.y * delta_time;
        }
        player_pos.x += normalized.x * delta_time;

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::SKYBLUE);
        
        d.draw_rectangle(
            ground_pos.x as i32,
            ground_pos.y as i32,
            1280,
            300,
            Color::RED
        );

        d.draw_circle_v(
            Vector2 {x:player_pos.x, y:player_pos.y},
            20.0,
            Color::BLACK,
        );

    };
        
        
}
