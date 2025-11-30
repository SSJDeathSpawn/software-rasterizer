use std::{f32::consts::PI, iter::once};

use itertools::Itertools;

use crate::{
    Canvas, Point,
    color::Color,
    math::{Vec3, Vec4},
    object::{Camera, Object},
};

pub fn circle2d(canvas: &mut Canvas, Point(cx, cy): Point, r: usize, filled: bool, col: u32) {
    assert!(cx + r <= canvas.width && cx >= r && cy + r <= canvas.height && cy >= r);
    let (cx, cy) = (cx as isize, cy as isize);
    let mut x = r as isize;
    let mut y = 0;

    let mut p = 1 - x;

    while x >= y {
        if filled {
            fill_span(canvas, cy + y, cx - x, cx + x, col);
            fill_span(canvas, cy - y, cx - x, cx + x, col);

            fill_span(canvas, cy + x, cx - y, cx + y, col);
            fill_span(canvas, cy - x, cx - y, cx + y, col);
        }

        set8(canvas, cx, cy, x, y, col);

        y += 1;
        if p <= 0 {
            p += 2 * y + 1;
        } else {
            x -= 1;
            p += 2 * (y - x) + 1;
        }
    }
}

fn set8(canvas: &mut Canvas, cx: isize, cy: isize, x: isize, y: isize, col: u32) {
    let pts = [
        (cx + x, cy + y),
        (cx + y, cy + x),
        (cx - y, cy + x),
        (cx - x, cy + y),
        (cx - x, cy - y),
        (cx - y, cy - x),
        (cx + y, cy - x),
        (cx + x, cy - y),
    ];
    for (px, py) in pts {
        if px >= 0 && py >= 0 {
            canvas.set(px as usize, py as usize, col);
        }
    }
}

fn fill_span(canvas: &mut Canvas, y: isize, xl: isize, xr: isize, col: u32) {
    if y < 0 {
        return;
    }
    let (yl, yr) = (xl.max(0), xr.max(0));
    for x in yl..=yr {
        canvas.set(x as usize, y as usize, col);
    }
}

pub fn polygon2d(canvas: &mut Canvas, pts: &[Point], filled: bool, col: u32) {
    assert!(fits_rect(canvas, pts));
    let pts = sort_clockwise(pts);
    if filled {
        let first = pts[0];
        let pts = pts
            .into_iter()
            .chain(once(first))
            .map(|Point(x, y)| (x as f32 + 0.5, y as f32 + 0.5));
        let edges: Vec<((f32, f32), (f32, f32))> = pts.tuple_windows().collect_vec();
        for y in 0..canvas.height {
            let Y = y as f32 + 0.5;
            let int_edges = edges
                .iter()
                .filter(|((_, y0), (_, y1))| y0.min(*y1) <= Y && Y < y0.max(*y1));
            let int_x = int_edges
                .map(|((x0, y0), (x1, y1))| {
                    let dy = y1 - y0;
                    let dx = x1 - x0;
                    let t = (Y - y0) / dy;
                    x0 + t * dx
                })
                .sorted_by(|x0, x1| x0.total_cmp(x1))
                .map(|x| x.round() as usize)
                .collect_vec();
            for range in int_x.chunks_exact(2) {
                for x in (range[0])..=(range[1]) {
                    canvas.set(x, y, col);
                }
            }
        }
    } else {
        for point_pair in pts.windows(2) {
            thinline2d(canvas, point_pair[0], point_pair[1], col);
        }
    }
}

fn fits_rect(canvas: &Canvas, pts: &[Point]) -> bool {
    let leftmost = pts.iter().fold(pts[0].0, |x0, Point(x1, _)| x0.min(*x1));
    let rightmost = pts.iter().fold(pts[0].0, |x0, Point(x1, _)| x0.max(*x1));
    let topmost = pts.iter().fold(pts[0].1, |y0, Point(_, y1)| y0.min(*y1));
    let bottommost = pts.iter().fold(pts[0].1, |y0, Point(_, y1)| y0.max(*y1));
    leftmost > 0 && rightmost <= canvas.width && topmost > 0 && bottommost <= canvas.height
}

fn sort_clockwise(pts: &[Point]) -> Vec<Point> {
    let mut pts: Vec<Point> = pts.to_vec();
    let (sx, sy) = pts.iter().fold((0, 0), |p0, p1| (p0.0 + p1.0, p0.1 + p1.1));
    let cx = sx as f32 / pts.len() as f32;
    let cy = sy as f32 / pts.len() as f32;

    pts.sort_by(|Point(x1, y1), Point(x2, y2)| {
        let a1 = (*y1 as f32 - cy).atan2(*x1 as f32 - cx);
        let a2 = (*y2 as f32 - cy).atan2(*x2 as f32 - cx);
        a1.total_cmp(&a2)
    });

    pts
}

pub fn line2d(
    canvas: &mut Canvas,
    Point(x0, y0): Point,
    Point(x1, y1): Point,
    thickness: usize,
    col: u32,
) {
    if thickness == 1 {
        thinline2d(canvas, Point(x0, y0), Point(x1, y1), col);
    } else {
        let angle = (y1 as f32 - y0 as f32).atan2(x1 as f32 - x0 as f32);
        let points = [
            Point(
                x0 + (thickness as f32 * (angle + PI / 2.).cos()) as usize,
                y0 + (thickness as f32 * (angle + PI / 2.).sin()) as usize,
            ),
            Point(
                x0 + (thickness as f32 * (angle - PI / 2.).cos()) as usize,
                y0 + (thickness as f32 * (angle - PI / 2.).sin()) as usize,
            ),
            Point(
                x1 + (thickness as f32 * (angle - PI / 2.).cos()) as usize,
                y1 + (thickness as f32 * (angle - PI / 2.).sin()) as usize,
            ),
            Point(
                x1 + (thickness as f32 * (angle + PI / 2.).cos()) as usize,
                y1 + (thickness as f32 * (angle + PI / 2.).sin()) as usize,
            ),
        ];
        polygon2d(canvas, &points, true, col);
    }
}

fn thinline2d(canvas: &mut Canvas, Point(x0, y0): Point, Point(x1, y1): Point, col: u32) {
    let p0 = Point(x0, y0);
    let p1 = Point(x1, y1);
    if y1.abs_diff(y0) < x1.abs_diff(x0) {
        if x0 > x1 {
            line2d_low(canvas, p1, p0, col);
        } else {
            line2d_low(canvas, p0, p1, col);
        }
    } else if y0 > y1 {
        line2d_high(canvas, p1, p0, col);
    } else {
        line2d_high(canvas, p0, p1, col);
    }
}

fn line2d_high(canvas: &mut Canvas, Point(x0, y0): Point, Point(x1, y1): Point, col: u32) {
    let (x0, y0) = (x0 as isize, y0 as isize);
    let (x1, y1) = (x1 as isize, y1 as isize);

    let mut dx = x1 - x0;
    let dy = y1 - y0;
    let mut xi = 1;
    if dx < 0 {
        xi = -1;
        dx = -dx;
    }

    let mut p = (2 * dx) - dy;
    let mut x = x0;

    for y in y0..y1 {
        canvas.set(x as usize, y as usize, col);
        if p > 0 {
            x += xi;
            p += 2 * (dx - dy);
        } else {
            p += 2 * dx;
        }
    }
}

fn line2d_low(canvas: &mut Canvas, Point(x0, y0): Point, Point(x1, y1): Point, col: u32) {
    let (x0, y0) = (x0 as isize, y0 as isize);
    let (x1, y1) = (x1 as isize, y1 as isize);

    let dx = x1 - x0;
    let mut dy = y1 - y0;
    let mut yi = 1;
    if dy < 0 {
        yi = -1;
        dy = -dy;
    }

    let mut p = (2 * dy) - dx;
    let mut y = y0;

    for x in x0..x1 {
        canvas.set(x as usize, y as usize, col);
        if p > 0 {
            y += yi;
            p += 2 * (dy - dx);
        } else {
            p += 2 * dy;
        }
    }
}

pub fn triangle2d_3c(
    canvas: &mut Canvas,
    Point(x0, y0): Point,
    Point(x1, y1): Point,
    Point(x2, y2): Point,
    col1: u32,
    col2: u32,
    col3: u32,
) {
    let Bounds { lx, ly, hx, hy } =
        normalize_triangle2d(canvas, Point(x0, y0), Point(x1, y1), Point(x2, y2));
    let (x0, y0) = (x0 as f32, y0 as f32);
    let (x1, y1) = (x1 as f32, y1 as f32);
    let (x2, y2) = (x2 as f32, y2 as f32);

    let col1 = Color::from_argb(&col1);
    let col2 = Color::from_argb(&col2);
    let col3 = Color::from_argb(&col3);

    let det = (x0 - x2) * (y1 - y2) - (x1 - x2) * (y0 - y2);
    for y in ly as isize..=hy as isize {
        for x in lx as isize..=hx as isize {
            let u1 = (y1 - y2) * (x as f32 - x2) + (x2 - x1) * (y as f32 - y2);
            let u2 = (y2 - y0) * (x as f32 - x2) + (x0 - x2) * (y as f32 - y2);
            let u3 = det - u1 - u2;
            let u1_in = u1.signum() == det.signum() || u1 == 0.;
            let u2_in = u2.signum() == det.signum() || u2 == 0.;
            let u3_in = u3.signum() == det.signum() || u3 == 0.;
            if u1_in && u2_in && u3_in {
                let col = Color::mix([col1, col2, col3], [u1, u2, u3]);
                canvas.set(x as usize, y as usize, col.as_argb());
            }
        }
    }
}

struct Bounds {
    lx: usize,
    ly: usize,
    hx: usize,
    hy: usize,
}

fn normalize_triangle2d(
    canvas: &Canvas,
    Point(x0, y0): Point,
    Point(x1, y1): Point,
    Point(x2, y2): Point,
) -> Bounds {
    let lx = [x0, x1, x2].into_iter().reduce(usize::min).unwrap();
    let hx = [x0, x1, x2].into_iter().reduce(usize::max).unwrap();
    let ly = [y0, y1, y2].into_iter().reduce(usize::min).unwrap();
    let hy = [y0, y1, y2].into_iter().reduce(usize::max).unwrap();
    assert!(lx > 0 && ly > 0 && hx < canvas.width && hy < canvas.height);
    Bounds { lx, ly, hx, hy }
}

// pub fn cube3d(canvas: &mut Canvas, proj: Mat4, side: f32, centre: Vec3, col: u32) {
//     pub const CUBE_TRIS: &[[usize; 3]] = &[
//         // +X face
//         [0, 1, 3],
//         [0, 3, 2],
//         // -X face
//         [4, 6, 7],
//         [4, 7, 5],
//         // +Y face
//         [0, 4, 5],
//         [0, 5, 1],
//         // -Y face
//         [2, 3, 7],
//         [2, 7, 6],
//         // +Z face
//         [0, 2, 6],
//         [0, 6, 4],
//         // -Z face
//         [1, 5, 7],
//         [1, 7, 3],
//     ];
//     pub const CUBE_EDGES: &[[usize; 2]] = &[
//         // X edges
//         [0, 4],
//         [1, 5],
//         [2, 6],
//         [3, 7],
//         // Y edges
//         [0, 2],
//         [1, 3],
//         [4, 6],
//         [5, 7],
//         // Z edges
//         [0, 1],
//         [2, 3],
//         [4, 5],
//         [6, 7],
//     ];
//
//     let v_points = gen_cube_pts(side);
//     let v_world: Vec<Vec4> = v_points
//         .into_iter()
//         .map(|v| v + centre.extend_vec4(0.))
//         .collect();
//     dbg!(&v_world);
//     let v_clip: Vec<Vec4> = v_world.into_iter().map(|v| v * proj).collect();
//     let v_ndc: Vec<Vec3> = v_clip
//         .iter()
//         .map(|v| Vec3::new(v.x, v.y, v.z) / v.w)
//         .collect();
//
//     dbg!(&v_ndc);
//
//     let screen = v_ndc
//         .into_iter()
//         .map(|v| {
//             Vec3::new(
//                 (v.x * 0.5 + 0.5) * canvas.width as f32,          // x
//                 (1.0 - (v.y * 0.5 + 0.5)) * canvas.height as f32, // y flip
//                 v.z,
//             )
//         })
//         .collect_vec();
//
//     for [i1, i2] in CUBE_EDGES {
//         let p1 = Point(screen[*i1].x as usize, screen[*i1].y as usize);
//         let p2 = Point(screen[*i2].x as usize, screen[*i2].y as usize);
//         line2d(canvas, p1, p2, 3, col);
//     }
// }

pub fn draw_3d(canvas: &mut Canvas, Camera { proj, view }: &Camera, obj: &Object) {
    let v_points = obj.mesh.vertices.clone();
    let v_world: Vec<Vec4> = v_points
        .into_iter()
        .map(|v| (obj.transform.translation + obj.transform.rotation.to_mat() * v).extend_vec4(1.))
        .collect();
    let v_clip: Vec<Vec4> = v_world.into_iter().map(|v| *proj * v).collect();
    let v_ndc: Vec<Vec3> = v_clip
        .into_iter()
        .map(|v| Vec3::new(v.x, v.y, v.z) / v.w)
        .collect();

    let screen = v_ndc
        .into_iter()
        .map(|v| {
            Vec3::new(
                (v.x * 0.5 + 0.5) * canvas.width as f32,          // x
                (1.0 - (v.y * 0.5 + 0.5)) * canvas.height as f32, // y flip
                v.z,
            )
        })
        .collect_vec();

    for [i1, i2, i3] in &obj.mesh.indices {
        let get_point = |i: &usize| screen.get(*i).expect("No vertex with index");
        let [p1, p2, p3] = [get_point(i1), get_point(i2), get_point(i3)];
        triangle2d_3c(
            canvas,
            Point(p1.x as usize, p1.y as usize),
            Point(p2.x as usize, p2.y as usize),
            Point(p3.x as usize, p3.y as usize),
            obj.material.as_argb(),
            obj.material.as_argb(),
            obj.material.as_argb(),
        );
    }
}

// pub fn spinning_cube3d_hollow(
//     canvas: &mut Canvas,
//     proj: Mat4,
//     side: f32,
//     centre: Vec3,
//     angle: f32,
//     thickness: usize,
//     col: u32,
// ) {
//     pub const CUBE_EDGES: &[[usize; 2]] = &[
//         // X edges
//         [0, 4],
//         [1, 5],
//         [2, 6],
//         [3, 7],
//         // Y edges
//         [0, 2],
//         [1, 3],
//         [4, 6],
//         [5, 7],
//         // Z edges
//         [0, 1],
//         [2, 3],
//         [4, 5],
//         [6, 7],
//     ];
//
//     let rot_matrix = rot_mat(angle);
//
//     let v_points = gen_cube_pts(side);
//     let v_world: Vec<Vec4> = v_points
//         .into_iter()
//         .map(|v| (v * rot_matrix) + centre.extend_vec4(0.))
//         .collect();
//
//     // dbg!(&v_world);
//
//     let v_clip: Vec<Vec4> = v_world.into_iter().map(|v| v * proj).collect();
//     let v_ndc: Vec<Vec3> = v_clip
//         .iter()
//         .map(|v| Vec3::new(v.x, v.y, v.z) / v.w)
//         .collect();
//
//     // dbg!(&v_ndc);
//
//     let screen = v_ndc
//         .into_iter()
//         .map(|v| {
//             Vec3::new(
//                 (v.x * 0.5 + 0.5) * canvas.width as f32,          // x
//                 (1.0 - (v.y * 0.5 + 0.5)) * canvas.height as f32, // y flip
//                 v.z,
//             )
//         })
//         .collect_vec();
//
//     for [i1, i2] in CUBE_EDGES {
//         let p1 = Point(screen[*i1].x as usize, screen[*i1].y as usize);
//         let p2 = Point(screen[*i2].x as usize, screen[*i2].y as usize);
//         line2d(canvas, p1, p2, thickness, col);
//     }
// }

// pub fn spinning_cube3d(
//     canvas: &mut Canvas,
//     proj: Mat4,
//     side: f32,
//     centre: Vec3,
//     angle: f32,
//     col: u32,
// ) {
//     pub const CUBE_TRIS: &[[usize; 3]] = &[
//         // +X face
//         [0, 1, 3],
//         [0, 3, 2],
//         // -X face
//         [4, 6, 7],
//         [4, 7, 5],
//         // +Y face
//         [0, 4, 5],
//         [0, 5, 1],
//         // -Y face
//         [2, 3, 7],
//         [2, 7, 6],
//         // +Z face
//         [0, 2, 6],
//         [0, 6, 4],
//         // -Z face
//         [1, 5, 7],
//         [1, 7, 3],
//     ];
//     pub const CUBE_EDGES: &[[usize; 2]] = &[
//         // X edges
//         [0, 4],
//         [1, 5],
//         [2, 6],
//         [3, 7],
//         // Y edges
//         [0, 2],
//         [1, 3],
//         [4, 6],
//         [5, 7],
//         // Z edges
//         [0, 1],
//         [2, 3],
//         [4, 5],
//         [6, 7],
//     ];
//
//     let rot_matrix = rot_mat(angle);
//
//     let v_points = gen_cube_pts(side);
//     let v_world: Vec<Vec4> = v_points
//         .into_iter()
//         .map(|v| (v * rot_matrix) + centre.extend_vec4(0.))
//         .collect();
//     // dbg!(&v_world);
//     let v_clip: Vec<Vec4> = v_world.into_iter().map(|v| v * proj).collect();
//     let v_ndc: Vec<Vec3> = v_clip
//         .iter()
//         .map(|v| Vec3::new(v.x, v.y, v.z) / v.w)
//         .collect();
//
//     // dbg!(&v_ndc);
//
//     let screen = v_ndc
//         .into_iter()
//         .map(|v| {
//             Vec3::new(
//                 (v.x * 0.5 + 0.5) * canvas.width as f32,          // x
//                 (1.0 - (v.y * 0.5 + 0.5)) * canvas.height as f32, // y flip
//                 v.z,
//             )
//         })
//         .collect_vec();
//
//     for [i1, i2] in CUBE_EDGES {
//         let p1 = Point(screen[*i1].x as usize, screen[*i1].y as usize);
//         let p2 = Point(screen[*i2].x as usize, screen[*i2].y as usize);
//         line2d(canvas, p1, p2, 3, col);
//     }
// }
