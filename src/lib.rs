use crate::{renderer::Scene, screen::Screen};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

pub mod renderer;
pub mod screen;
pub mod point;
pub mod segment;
pub mod occluder;
pub mod drawable;
pub mod rect;
pub mod colour;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub struct Game {
    scene: Scene,
    screen: Screen,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn init_game() -> Game {
    Game {
        screen: Screen::new(256, 144),
        scene: renderer::init_scene(),
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn frame_buffer_pointer(game: &Game) -> *const u8 {
    game.screen.pixels.as_ptr()
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn render_frame(game: &mut Game, mouse_x: isize, mouse_y: isize) {
    renderer::render(&mut game.screen, &game.scene, mouse_x, mouse_y);
}