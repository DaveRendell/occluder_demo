use crate::{colour::Colour, point::Point};

pub struct Screen {
    pub pixels: Vec<u8>,
    pub width: isize,
    pub height: isize,
}

impl Screen {
    pub fn new(width: isize, height: isize) -> Self {
        Self {
            pixels: vec![0; (width * height * 4).try_into().unwrap()],
            width,
            height
        }
    }

    pub fn wipe(&mut self) {
        for pixel in &mut self.pixels { *pixel = 0; }
    }

    pub fn set_pixel(&mut self, p: Point, colour: Colour) {
        if p.x < 0 || p.x >= self.width || p.y < 0 || p.y >= self.height {
            return;
        }
        let result: Result<usize, _> = ((p.y * self.width + p.x) * 4).try_into();
        if let Ok(i) = result {
            self.pixels[i + 0] = colour.r;
            self.pixels[i + 1] = colour.g;
            self.pixels[i + 2] = colour.b;
            self.pixels[i + 3] = 0xFF; // a
        }
    }
}