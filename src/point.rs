use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub fn sub(&self, other: &Point) -> Point {
        return Point { x: self.x - other.x, y: self.y - other.y };
    }

    pub fn cross(&self, other: &Point) -> isize {
        return self.x * other.y - self.y * other.x;
    }

    pub fn compare_angle(&self, other: &Point) -> Ordering {
        return self.cross(other).cmp(&0);
    }
}