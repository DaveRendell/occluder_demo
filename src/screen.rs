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
}