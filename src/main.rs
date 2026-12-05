use occluder_test::{renderer, screen::Screen};
use raylib::prelude::*;

const WIDTH: isize = 4 * 256;
const HEIGHT: isize = 4 * 144;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Occluder test")
        .build();

    rl.set_target_fps(60);

    let image = Image::gen_image_color(
        256,
        144,
        Color::BLACK,
    );

    let mut texture = rl
        .load_texture_from_image(&thread, &image)
        .unwrap();
    
    while !rl.window_should_close() {
        let pixels = renderer::render((rl.get_mouse_x() / 4).try_into().unwrap(), (rl.get_mouse_y() / 4).try_into().unwrap());

        texture.update_texture(&pixels).unwrap();

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture_ex(
            &texture, Vector2::zero(), 0.0, 4.0, Color::WHITE);
        d.draw_fps(10, 10);
    }
}

