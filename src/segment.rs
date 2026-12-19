use crate::{colour::Colour, drawable::Drawable, occluder::Occluder, point::Point, screen::Screen};

pub struct Segment {
    pub a: Point,
    pub b: Point,
}

impl Segment {
    pub fn visible_edges(&self, origin: &Point) -> (Point, Point) {
        if self.a.sub(origin).compare_angle(&self.b.sub(origin)).is_ge() {
            (self.a.clone(), self.b.clone())
        } else {
            (self.b.clone(), self.a.clone())
        }
    }

    pub fn intersects(&self, other: Segment) -> bool {
        let Segment { a, b } = self;
        let Segment { a: c, b: d } = other;
        let s = b.sub(&a);
        let denom = d.sub(&c).cross(&s);
        
        if denom == 0 { return false; }

        let t_num = a.sub(&c).cross(&s);

        if denom > 0 {
            if t_num < 0 || t_num > denom { return false; }
            let u_num = a.sub(&c).cross(&d.sub(&c));
            if u_num < 0 || u_num > denom { return false; }
        }

        if denom < 0 {
            if t_num > 0 || t_num < denom { return false; }
            let u_num = a.sub(&c).cross(&d.sub(&c));
            if u_num > 0 || u_num < denom { return false; }
        }

        return true
    }

    
}

impl Occluder for Segment {
    fn shadows(&self, point: &Point, from: &Point) -> bool {
        return self.intersects(Segment { a: *from, b: *point })
    }
}

impl Drawable for Segment {
    fn draw(&self, screen: &mut Screen, colour: Colour) {
        
        let Segment {a, b} = self;
        let dx = (b.x - a.x).abs();
        let dy = -(b.y - a.y).abs();

        let sx = if a.x < b.x { 1 } else { -1 };
        let sy = if a.y < b.y { 1 } else { -1 };

        let mut x = a.x;
        let mut y = a.y;
        let mut error = dx + dy;

        loop {
            screen.set_pixel(Point { x, y }, colour.clone());

            if x == b.x && y == b.y {
                break;
            }

            let e2 = 2 * error;
            if e2 >= dy {
                error += dy;
                x += sx;
            }
            if e2 <= dx {
                error += dx;
                y += sy;
            }
        }
    }
}