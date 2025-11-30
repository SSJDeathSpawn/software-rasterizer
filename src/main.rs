mod handlers;
use std::fs::File;

use memmap2::MmapMut;
use razor::{
    Canvas,
    color::Color,
    math::{Mat4, Vec3, Vec4},
    object::{Camera, Mesh, Object, Rotation, Transform},
};
use wayland_client::{
    Connection, QueueHandle,
    protocol::{wl_buffer, wl_surface},
};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

const WIDTH: usize = 16 * 90;
const HEIGHT: usize = 9 * 90;

#[derive(Debug, Default)]
struct State {
    running: bool,
    base_surface: Option<wl_surface::WlSurface>,
    buffer: Option<wl_buffer::WlBuffer>,
    wm_base: Option<xdg_wm_base::XdgWmBase>,
    shm_file: Option<File>,
    mmap: Option<MmapMut>,
    xdg_surface: Option<(xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel)>,
    configured: bool,
}

impl State {
    fn init_xdg_surface(&mut self, qh: &QueueHandle<State>) {
        let wm_base = self.wm_base.as_ref().unwrap();
        let base_surface = self.base_surface.as_ref().unwrap();

        let xdg_surface = wm_base.get_xdg_surface(base_surface, qh, ());
        let toplevel = xdg_surface.get_toplevel(qh, ());
        toplevel.set_title("A simple window!".into());
        toplevel.set_max_size(WIDTH as i32, HEIGHT as i32);
        toplevel.set_min_size(WIDTH as i32, HEIGHT as i32);

        base_surface.commit();

        self.xdg_surface = Some((xdg_surface, toplevel));
    }
}

const STAR: [(usize, usize); 10] = [
    (820, 405),
    (776, 363),
    (750, 309),
    (698, 338),
    (639, 346),
    (650, 405),
    (639, 463),
    (698, 471),
    (750, 500),
    (776, 446),
];

const OUTER: [(usize, usize); 5] = [(820, 405), (750, 309), (639, 346), (639, 463), (750, 500)];
const INNER: [(usize, usize); 5] = [(800, 346), (689, 309), (620, 405), (689, 500), (800, 463)];

fn gen_cube_pts(side: f32) -> Vec<Vec4> {
    let half = side / 2.0;
    let mut out = Vec::with_capacity(8);

    for i in 0..8 {
        let x = if (i & 1) == 0 { half } else { -half };
        let y = if (i & 2) == 0 { half } else { -half };
        let z = if (i & 4) == 0 { half } else { -half };

        out.push(Vec4::new(x, y, z, 1.0));
    }

    out
}

pub const CUBE_TRIS: &[[usize; 3]] = &[
    // +X face
    [0, 1, 3],
    [0, 3, 2],
    // -X face
    [4, 6, 7],
    [4, 7, 5],
    // +Y face
    [0, 4, 5],
    [0, 5, 1],
    // -Y face
    [2, 3, 7],
    [2, 7, 6],
    // +Z face
    [0, 2, 6],
    [0, 6, 4],
    // -Z face
    [1, 5, 7],
    [1, 7, 3],
];

fn main() {
    let conn = Connection::connect_to_env().unwrap();

    let mut event_queue = conn.new_event_queue();
    let qh = event_queue.handle();

    let display = conn.display();
    display.get_registry(&qh, ());

    let mut state = State {
        running: true,
        ..Default::default()
    };

    let mut screen = Canvas::new(WIDTH, HEIGHT);
    let bg_color = Color::new(13, 4, 56, 255);
    screen.clear(bg_color.as_argb());

    let line_col = Color::new(255, 250, 214, 255);

    let proj = razor::view::perspective_proj(0.1, 1000.0, 16.0 / 9.0, 70.0);
    let mut t = 0.;
    dbg!(proj);

    let pts = gen_cube_pts(2.);

    let mut cube = Object {
        mesh: Mesh {
            vertices: pts.into_iter().map(|v| Vec3::new(v.x, v.y, v.z)).collect(),
            indices: CUBE_TRIS.to_vec(),
        },
        transform: Transform {
            translation: Vec3 {
                x: 0.,
                y: -1.5,
                z: -10.0,
            },
            ..Default::default()
        },
        material: line_col,
    };

    let camera = Camera {
        proj,
        view: Mat4::new([
            [1., 0., 0., 0.],
            [0., 1., 0., 0.],
            [0., 0., 1., 0.],
            [0., 0., 0., 1.],
        ]),
    };

    while state.running {
        event_queue.blocking_dispatch(&mut state).unwrap();
        if state.configured && state.mmap.is_some() {
            let mmap = state.mmap.as_mut().unwrap();
            unsafe { screen.copy(mmap.as_mut_ptr() as *mut u32) };

            let surface = state.base_surface.as_ref().unwrap();
            let buffer = state.buffer.as_ref().unwrap();
            surface.attach(Some(buffer), 0, 0);
            surface.commit();
            // let p0 = (WIDTH / 2 - 100, HEIGHT / 2 - 100);
            // let p1 = (WIDTH / 2 + 100, HEIGHT / 2 + 100);
            // razor::polygon2d(&mut screen, &STAR, true, line_col.as_argb());
            // razor::line2d(&mut screen, p0, p1, 10, 0xFFDD0000);

            // razor::triangle2d_3c(
            //     &mut screen,
            //     Point(500, 200),
            //     Point(100, 600),
            //     Point(1000, 700),
            //     0xFFFF0000,
            //     0xFF00FF00,
            //     0xFF0000FF,
            // );
            //
            screen.clear(bg_color.as_argb());
            cube.transform.rotation = Rotation::new(Vec3::new(0., 1., 0.), t);
            razor::draw_3d(&mut screen, &camera, &cube);
            // razor::spinning_cube3d(
            //     &mut screen,
            //     proj,
            //     2., // side length
            //     razor::math::Vec3 {
            //         x: 0.,
            //         y: -1.5,
            //         z: -10.0,
            //     },
            //     t,
            //     line_col.as_argb(),
            // );

            t += 0.03;
        }
    }
}
