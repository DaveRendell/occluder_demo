use crate::screen::Screen;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

pub mod renderer;
pub mod screen;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn get_pixels(mouse_x: isize, mouse_y: isize) -> Vec<u8> {
    return renderer::render(mouse_x, mouse_y);
}