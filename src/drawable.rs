use crate::{colour::Colour, screen::Screen};

pub trait Drawable {
    fn draw(&self, screen: &mut Screen, colour: Colour);
}