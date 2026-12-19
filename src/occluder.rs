use crate::point::Point;

pub trait Occluder {
    fn shadows(&self, point: &Point, from: &Point) -> bool;
}