mod handlers;
use std::{
    f32::consts::PI,
    fs::{File, OpenOptions, write},
    io::{Write, stdout},
    time::Instant,
};

use memmap2::MmapMut;
use razor::{
    Canvas, Point,
    color::Color,
    math::{Mat4, Vec3, Vec4},
    object::{Camera, Mesh, Object, Rotation, Transform, Vertex, World},
};
use wayland_client::{
    Connection, Proxy, QueueHandle,
    protocol::{wl_buffer, wl_callback, wl_surface},
};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

const WIDTH: usize = 16 * 90;
const HEIGHT: usize = 9 * 90;
const BG_COLOUR: Color = Color {
    r: 13,
    g: 4,
    b: 56,
    a: 255,
};

#[derive(Debug, Default)]
pub(crate) struct State {
    running: bool,
    base_surface: Option<wl_surface::WlSurface>,
    buffer: Option<wl_buffer::WlBuffer>,
    wm_base: Option<xdg_wm_base::XdgWmBase>,
    shm_file: Option<File>,
    mmap: Option<MmapMut>,
    frame_callback: Option<wl_callback::WlCallback>,
    xdg_surface: Option<(xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel)>,
    configured: bool,
    screen: Canvas,
    world: World,
    last_frame: u32,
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
        if self.frame_callback.is_none() {
            self.frame_callback = Some(base_surface.frame(qh, ()));
        }

        self.xdg_surface = Some((xdg_surface, toplevel));
    }
}

const STAR: [Point; 10] = [
    Point(820, 405),
    Point(776, 363),
    Point(750, 309),
    Point(698, 338),
    Point(639, 346),
    Point(650, 405),
    Point(639, 463),
    Point(698, 471),
    Point(750, 500),
    Point(776, 446),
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

    state.screen = Canvas::new(WIDTH, HEIGHT);
    state.screen.clear(BG_COLOUR.as_argb());

    let line_col = Color::new(255, 250, 214, 255);

    let proj = razor::view::perspective_proj_new(0.1, 1000.0, 16.0 / 9.0, 70.0);

    let pts = gen_cube_pts(2.);

    let mut rot_col = 0;

    let cube = Object {
        mesh: Mesh {
            vertices: pts
                .into_iter()
                .map(|v| {
                    let col = match rot_col {
                        0 => Color::new(255, 0, 0, 255),
                        1 => Color::new(0, 255, 0, 255),
                        2 => Color::new(0, 0, 255, 255),
                        _ => unreachable!(),
                    };
                    rot_col = (rot_col + 1) % 3;
                    Vertex {
                        position: Vec3::new(v.x, v.y, v.z),
                        colour: col,
                    }
                })
                .collect(),
            indices: CUBE_TRIS.to_vec(),
        },
        transform: Transform {
            translation: Vec3 {
                x: 0.,
                y: 1.5,
                z: -10.0,
            },
            ..Default::default()
        },
        material: line_col,
    };

    let camera = Camera {
        proj,
        view: Mat4::identity(),
    };

    state.world.camera = camera;
    state.world.objects.push(cube);

    while state.running {
        event_queue.blocking_dispatch(&mut state).unwrap();
        if state.configured && state.mmap.is_some() {
            // Render Loop BEGIN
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

            // if idx < 65 {
            //     let mut options = OpenOptions::new();
            //     options.write(true).create(true);
            //     let mut file = options
            //         .open(format!("img{idx}.ppm"))
            //         .expect("Could not open file");
            //     file.write_fmt(format_args!("P6\n{} {}\n255\n", WIDTH, HEIGHT))
            //         .expect("Could not write");
            //
            //     file.write_all(
            //         &screen
            //             .pixels
            //             .iter()
            //             .flat_map(|v| Color::from_argb(v).as_rgb())
            //             .collect::<Vec<u8>>(),
            //     )
            //     .expect("Could not write pixels");
            //     idx += 1;
            // }
            // // razor::spinning_cube3d(
            // //     &mut screen,
            // //     proj,
            // //     2., // side length
            // //     razor::math::Vec3 {
            // //         x: 0.,
            // //         y: -1.5,
            // //         z: -10.0,
            // //     },
            // //     t,
            // //     line_col.as_argb(),
            // // );
            // //
            // //
            // t += 0.03;
            // //Render loop END
            // //Put on screen

            // let mmap = state.mmap.as_mut().unwrap();
            // unsafe { screen.copy(mmap.as_mut_ptr() as *mut u32) };
            //
            // let surface = state.base_surface.as_ref().unwrap();
            // let buffer = state.buffer.as_ref().unwrap();
            // surface.attach(Some(buffer), 0, 0);
            // surface.commit();
        }
    }
}

pub(crate) fn draw(state: &mut State, timestamp: u32) {
    let start = Instant::now();
    let timef = timestamp as f32 / 1000.;
    let duration = 7.;
    let angle = (timef - (timef / duration).floor() * duration) * 2. * PI / duration;
    state.screen.clear(BG_COLOUR.as_argb());
    state.world.objects.first_mut().unwrap().transform.rotation =
        Rotation::new(Vec3::new(0., 1., 0.), angle);
    razor::draw_3d(
        &mut state.screen,
        &state.world.camera,
        state.world.objects.first().unwrap(),
    );
    let elapsed = Instant::now() - start;
    let mut stdout = stdout().lock();
    print!("\x1b[2K\rTime taken: {}ms", elapsed.as_millis());
    stdout.flush().unwrap();
}
