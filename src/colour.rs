#[derive(Debug, Clone)]
pub struct Colour {
    pub r: u8, pub g: u8, pub b: u8
}

impl Colour {
    pub const RED: Colour = Colour { r: 0xff, g: 0, b: 0 };
    pub const GREEN: Colour = Colour { r: 0, g: 0xff, b: 0 };
    pub const BLUE: Colour = Colour { r: 0, g: 0, b: 0xff };
}