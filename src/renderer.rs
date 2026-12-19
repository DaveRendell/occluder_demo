use crate::{colour::Colour, drawable::Drawable, occluder::Occluder, point::Point, rect::Rect, screen::Screen, segment::Segment};

pub struct Scene {
    segments: Vec<Segment>,
    rects: Vec<Rect>,
}

pub fn init_scene() -> Scene {
    let segments = [
        Segment {
            a: Point { x: 20, y: 40 },
            b: Point { x: 40, y: 40 },
        },
        Segment {
            a: Point { x: 60, y: 40 },
            b: Point { x: 80, y: 40 },
        },
        Segment {
            a: Point { x: 100, y: 40 },
            b: Point { x: 120, y: 40 },
        },
        Segment {
            a: Point { x: 140, y: 40 },
            b: Point { x: 160, y: 40 },
        },
        Segment {
            a: Point { x: 180, y: 40 },
            b: Point { x: 200, y: 40 },
        },
        Segment {
            a: Point { x: 220, y: 40 },
            b: Point { x: 240, y: 40 },
        },
    ];

    let rectangles = [
        Rect {
            top_left: Point { x: 20, y: 60 },
            width: 40,
            height: 40,
        },
        Rect {
            top_left: Point { x: 80, y: 60 },
            width: 40,
            height: 40,
        },
        Rect {
            top_left: Point { x: 140, y: 60 },
            width: 40,
            height: 40,
        },
        Rect {
            top_left: Point { x: 200, y: 60 },
            width: 40,
            height: 40,
        },
    ];

    return Scene { segments: Vec::from(segments), rects: Vec::from(rectangles) };
}

pub fn render(screen: &mut Screen, scene: &Scene, mouse_x: isize, mouse_y: isize) {
    screen.wipe();
    
    let Scene { segments, rects: rectangles } = scene;
    let occluders: Vec<_> = segments.iter()
        .map(|s| s as &dyn Occluder)
        .chain(rectangles.iter().map(|r| r as &dyn Occluder))
        .collect();

    let origin = Point {
        x: mouse_x,
        y: mouse_y,
    };
    cast_light(screen, origin, 60, &occluders);

    let colour = Colour { r: 63, g: 195, b: 63 };
    segments.iter().for_each(|s| s.draw(screen, colour.clone()));
    rectangles.iter().for_each(|r| r.draw(screen, colour.clone()));
}

fn cast_light(
    screen: &mut Screen,
    origin: Point,
    radius: isize,
    occluders: &[&dyn Occluder],
) {
    let radius_squared = radius * radius;
    for y in origin.y - radius..origin.y + radius + 1 {
        for x in origin.x - radius..origin.x + radius + 1 {
            let p = Point { x, y };
            let x_dist: isize = x - origin.x;
            let y_dist: isize = y - origin.y;
            let dist_squared = x_dist * x_dist + y_dist * y_dist;
            if dist_squared > radius_squared { continue; }

            if occluders.iter().any(|occluder| occluder.shadows(&p, &origin)) {
                continue;
            }

            let band: usize = ((5 * dist_squared) / radius_squared) as usize;
            if band < 5 {
                let colour_value = (32 * (5 - band)) as u8;
                let colour = Colour { r: colour_value, g: colour_value, b: colour_value };
                screen.set_pixel(Point { x, y }, colour);
            }
        }
    }
}
