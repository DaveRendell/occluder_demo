use crate::{drawable::Drawable, occluder::Occluder, point::Point};

pub struct Rect {
    pub top_left: Point,
    pub width: isize,
    pub height: isize,
}

impl Occluder for Rect {
    fn shadows(&self, point: &Point, from: &Point) -> bool {
        if from.x >= self.top_left.x && from.x < self.top_left.x + self.width && from.y >= self.top_left.y && from.y < self.top_left.y + self.height { return false; }
        if isize::max(point.x, from.x) < self.top_left.x { return false; }
        if isize::min(point.x, from.x) >= self.top_left.x + self.width { return false; }
        if isize::max(point.y, from.y) < self.top_left.y { return false; }
        if isize::min(point.y, from.y) >= self.top_left.y + self.height { return false; }
        
        let d = point.sub(from);
        let cx = 2 * self.top_left.x + self.width - 2 * from.x;
        let cy = 2 * self.top_left.y + self.height - 2 * from.y;
        let c = Point { x: cx, y: cy };

        return d.cross(&c).abs() <= d.x.abs() * self.height + d.y.abs() * self.width;
    }
}

impl Drawable for Rect {
    fn draw(&self, screen: &mut crate::screen::Screen, colour: crate::colour::Colour) {
        let Rect { top_left: p, width: w, height: h } = self;
        for py in p.y..p.y + h {
            for px in p.x..p.x + w {
                screen.set_pixel(Point { x: px, y: py }, colour.clone());
            }
        }
    }
}