use crate::screen::Screen;
use std::cmp::{self, Ordering};

// TODO
// Colour struct

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Point {
    x: isize,
    y: isize,
}

impl Point {
    fn sub(&self, other: &Point) -> Point {
        return Point { x: self.x - other.x, y: self.y - other.y };
    }

    fn cross(&self, other: &Point) -> isize {
        return self.x * other.y - self.y * other.x;
    }

    fn compare_angle(&self, other: &Point) -> Ordering {
        // let h_a = if self.y < 0 || (self.y == 0 && self.x < 0) { 1 } else { 0 };
        // let h_b = if other.y < 0 || (other.y == 0 && other.x < 0) { 1 } else { 0 };

        // if (h_a != h_b) { return h_a.cmp(&h_b); }

        return self.cross(other).cmp(&0);
    }
}

struct Segment {
    a: Point,
    b: Point,
}

impl Segment {
    fn visible_edges(&self, origin: &Point) -> (Point, Point) {
        if self.a.sub(origin).compare_angle(&self.b.sub(origin)).is_ge() {
            (self.a.clone(), self.b.clone())
        } else {
            (self.b.clone(), self.a.clone())
        }
    }

    fn intersects(&self, other: Segment) -> bool {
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

    fn shadows(&self, point: &Point, from: &Point) -> bool {
        return self.intersects(Segment { a: *from, b: *point })
    }
}

pub fn render(screen: &mut Screen, mouse_x: isize, mouse_y: isize) {
    // for y in 0..height {
    //     for x in 0..width {
    //         let i = (y * width + x) * 4;

    //         pixels[i] = (x * 255 / width) as u8;
    //         pixels[i + 1] = (y * 255 / width) as u8;
    //         pixels[i + 2] = 128;
    //         pixels[i + 3] = 255;
    //     }
    // }
    // draw_box(screen, Point { x: 20, y: 25 }, 30, 35, [0xff, 0, 0, 0xff]);
    // draw_circle(screen, Point { x: 360, y: 80 }, 60, [0, 0, 0xff, 0xff]);
    // draw_triangle(screen, Point { x: 120, y: 120 }, Point { x: 140, y: 140 }, Point { x: 160, y: 110 }, [0, 0xff, 0, 0xff]);
    
    
    // let a = Point { x: 55, y: 130};
    // let b = Point { x: 160, y: 20};
    // let o = Point { x: 0, y: 0 };
    // let d = Point { x: 3, y: 1};
    
    // draw_line(screen, &a, &b, [0xff, 0xff, 0, 0xff]);
    // let intersect = get_intersection(&a, &b, &o, &d);

    // match intersect {
    //     None => println!("No intersect"),
    //     Some(point) => draw_line(screen, &o, &point, [0xff, 0, 0, 0xff]),
    // }

    let segments = [
        Segment { a: Point { x: 20, y: 20 }, b: Point { x: 40, y: 20 } },
        Segment { a: Point { x: 20, y: 40 }, b: Point { x: 40, y: 40 } },
        Segment { a: Point { x: 20, y: 20 }, b: Point { x: 20, y: 40 } },
        Segment { a: Point { x: 40, y: 20 }, b: Point { x: 40, y: 40 } },
 
        Segment { a: Point { x: 60, y: 20 }, b: Point { x: 80, y: 20 } },
        Segment { a: Point { x: 60, y: 40 }, b: Point { x: 80, y: 40 } },
        Segment { a: Point { x: 60, y: 20 }, b: Point { x: 60, y: 40 } },
        Segment { a: Point { x: 80, y: 20 }, b: Point { x: 80, y: 40 } },

        Segment { a: Point { x: 100, y: 20 }, b: Point { x: 120, y: 20 } },
        Segment { a: Point { x: 100, y: 40 }, b: Point { x: 120, y: 40 } },
        Segment { a: Point { x: 100, y: 20 }, b: Point { x: 100, y: 40 } },
        Segment { a: Point { x: 120, y: 40 }, b: Point { x: 120, y: 20 } },
    ];

    // let origin = Point { x: 71, y: 80 };

    // let triangles = cast_light(&origin, &segments, 50);
    // let mut i = 0;
    // for [a, b, c] in triangles {
    //     let colour = if i % 2 == 0 { [0xff, 0, 0, 0x7f] } else { [0, 0xff, 0, 0x7f] };
    //     draw_triangle(screen, a, b, c, colour);

    //     i += 1
    // }

    let origin = Point { x: mouse_x, y: mouse_y };
    cast_light(screen, origin, 60, &segments, [0xff, 0, 0, 0xff]);
    
    for Segment { a, b } in segments.iter() {
        draw_line(screen, a, b, [0xff, 0xff, 0, 0xff]);
    }
}

fn set_pixel(
    screen: &mut Screen,
    p: Point,
    colour: [u8; 4],
) {
    if p.x < 0 || p.x >= screen.width || p.y < 0 || p.y >= screen._height {
        return;
    }
    let result: Result<usize, _> = ((p.y * screen.width + p.x) * 4).try_into();
    if let Ok(i) = result {
        screen.pixels[i..i + 4].copy_from_slice(&colour);
    }
}

fn draw_line(
    screen: &mut Screen,
    a: &Point,
    b: &Point,
    colour: [u8; 4],
) {
    let dx = (b.x - a.x).abs();
    let dy = - (b.y - a.y).abs();

    let sx = if a.x < b.x { 1 } else { -1 };
    let sy = if a.y < b.y { 1 } else { -1 };

    let mut x = a.x;
    let mut y = a.y;
    let mut error = dx + dy;

    loop {
        set_pixel(screen, Point { x, y }, colour);

        if x == b.x && y == b.y { break; }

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

fn draw_box(
    screen: &mut Screen,
    p: Point,
    w: isize,
    h: isize,
    colour: [u8; 4],
) {
    for py in p.y..p.y + h {
        for px in p.x..p.x + w {
            set_pixel(screen, Point { x: px, y: py }, colour);
        }
    }
}

fn draw_triangle(
    screen: &mut Screen,
    p1: Point,
    p2: Point,
    p3: Point,
    colour: [u8; 4],
) {
    // 2D Cross-Product (Half-Plane) method
    let x_min = cmp::min(cmp::min(p1.x, p2.x), p3.x);
    let x_max = cmp::max(cmp::max(p1.x, p2.x), p3.x);
    let y_min = cmp::min(cmp::min(p1.y, p2.y), p3.y);
    let y_max = cmp::max(cmp::max(p1.y, p2.y), p3.y);

    for px in x_min..x_max + 1 {
        for py in y_min..y_max + 1 {
            let d1 = (px - p2.x) * (p1.y - p2.y) - (p1.x - p2.x) * (py - p2.y);
            let d2 = (px - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (py - p3.y);
            let d3 = (px - p1.x) * (p3.y - p1.y) - (p3.x - p1.x) * (py - p1.y);
            let all_positive = d1 >= 0 && d2 >= 0 && d3 >= 0;
            let all_negative = d1 <= 0 && d2 <= 0 && d3 <= 0;
            if all_positive || all_negative {
                set_pixel(screen, Point { x: px, y: py }, colour);
            }
        }
    }

}

fn get_intersection(
    a: &Point, b: &Point,
    o: &Point, d: &Point,
) -> Option<Point> {
    let s = b.sub(&a);
    let denom = d.cross(&s);
    
    if denom == 0 { return None; }

    let t_num = a.sub(&o).cross(&s);

    if denom > 0 {
        if t_num < 0 { return None; }
        let u_num = a.sub(&o).cross(&d);
        if u_num < 0 || u_num > denom { return None; }
    }

    if denom < 0 {
        if t_num > 0 { return None; }
        let u_num = a.sub(&o).cross(&d);
        if u_num > 0 || u_num < denom { return None; }
    }

    let t = (t_num as f64) / (denom as f64);
    let x = o.x + (t * d.x as f64).round() as isize;
    let y = o.y + (t * d.y as f64).round() as isize;

    return Some(Point { x, y });
}

fn cast_ray<'a>(
    origin: &Point,
    direction: &Point,
    segments: impl Iterator<Item=&'a Segment>,
) -> Option<f64> {
    let mut closest: Option<f64> = None;

    for Segment { a, b } in segments {
        let s = b.sub(&a);
        let denom = direction.cross(&s);
        
        if denom == 0 { continue; }

        let t_num = a.sub(origin).cross(&s);

        if denom > 0 {
            if t_num < 0 { continue; }
            let u_num = a.sub(&origin).cross(&direction);
            if u_num < 0 || u_num > denom { continue; }
        }

        if denom < 0 {
            if t_num > 0 { continue; }
            let u_num = a.sub(&origin).cross(&direction);
            if u_num > 0 || u_num < denom { continue; }
        }

        let t = (t_num as f64) / (denom as f64);
        match closest {
            None => closest = Some(t),
            Some(old_best) if old_best > t => closest = Some(t),
            _ => {},
        }
    }

    return closest;
}

fn cast_light(
    screen: &mut Screen,
    origin: Point,
    radius: isize,
    occluders: &[Segment],
    colour: [u8; 4],
) {
    let radius_squared = radius * radius;
    for x in origin.x - radius..origin.x + radius + 1 {
        for y in origin.y - radius..origin.y + radius + 1 {
            let p = Point { x, y };
            if occluders.iter().any(|occluder| occluder.shadows(&p, &origin)) {
                continue;
            }
            let x_dist: isize = x - origin.x;
            let y_dist: isize = y - origin.y;
            let dist_squared = x_dist * x_dist + y_dist * y_dist; 
            if dist_squared <= radius_squared.try_into().unwrap() {
                set_pixel(screen, Point { x, y }, colour);
            }
        }
    }
}

fn draw_circle(
    screen: &mut Screen,
    p: Point,
    radius: isize,
    colour: [u8; 4],
) {
    let radius_squared = radius * radius;
    for px in p.x - radius..p.x + radius + 1 {
        for py in p.y - radius..p.y + radius + 1 {
            let x_dist: isize = px - p.x;
            let y_dist: isize = py - p.y;
            let dist_squared = x_dist * x_dist + y_dist * y_dist; 
            if dist_squared <= radius_squared.try_into().unwrap() {
                set_pixel(screen, Point { x: px, y: py }, colour);
            }
        }
    }
}
