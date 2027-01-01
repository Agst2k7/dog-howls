use raylib::{ffi::{CSSPalette, CheckCollisionRecs}, prelude::*};

const GRAVITY: f32 = 10.0;

//-------------------
// ENTITIES DECLARATION
//-------------------

struct Player {
    pos_x: f32,
    pos_y: f32,
    hitbox: Rectangle,
    health: i32, 
    speed: f32,
}

impl Player {
    fn new() -> Self {
        Self {
            pos_x: 100.0,
            pos_y: 700.0,
            health: 100,
            speed: 200.0,
        }
    }

    fn jump(&mut self) {
        self.pos_y -= 20.0;
    }

    fn take_damage(&mut self, damage: &i32) {
        self.health -= damage;
    }
}

struct Obstacle {
    pos_x: f32,
    pos_y: f32,
    hitbox: Rectangle,
}


fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("dog-howls")
        .build();

    //-------------------
    // ENTITIES
    //-------------------

    let mut player = Player::new();

    //-------------------
    // VARIABLES
    //-------------------
    
    
   
    //-------------------
    // MAIN LOOP
    //-------------------

    while !rl.window_should_close() {

        rl.set_target_fps(60);

        let delta_time = rl.get_frame_time();

        //-------------------
        // UPDATES
        //-------------------

        if player.pos_y < 700.0 {
            player.pos_y += GRAVITY;
        }

        // MOV
        
       
        if rl.is_key_down(KeyboardKey::KEY_SPACE) {
            player.jump();
        }

        //-------------------
        // DRAW
        //-------------------
 
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::SKYBLUE);
         
        d.draw_rectangle(
            player.pos_x as i32,
            player.pos_y as i32,
            20,
            20,
            Color::RED
        );

        //-------------------
        // DEBUG
        //-------------------

        println!("x: {}, y: {}", player.pos_x, player.pos_y);

    };
        
        
}
