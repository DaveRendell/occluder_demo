pub struct Screen {
    pub pixels: Vec<u8>,
    pub width: isize,
    pub _height: isize,
}

impl Screen {
    pub fn new(width: isize, _height: isize) -> Self {
        Self {
            pixels: vec![0; (width * _height * 4).try_into().unwrap()],
            width,
            _height
        }
    }
}