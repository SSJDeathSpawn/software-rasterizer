pub mod color;
pub mod draw;
pub mod math;
pub mod object;
pub mod view;

pub use draw::*;
use math::Mat4;

#[derive(Default, Debug, Clone)]
pub struct Canvas {
    pub pixels: Vec<u32>,
    pub z_buf: Vec<f32>,
    width: usize,
    height: usize,
}

// #[derive(Default, Debug, Clone)]
// pub struct World {
//     objects: Vec<Object>,
// }

// TODO: Redo the functions to use the new structs Mesh, Object and World. Setup a "pipeline" of
// adding objects to the world and then rendering them at the end of the cycle.

#[derive(Debug, Clone, Copy)]
pub struct Point(pub usize, pub usize);

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        let len = width.checked_mul(height).expect("overflow creating canvas");
        let pixels = vec![0u32; len];
        let z_buf = vec![0.; len];
        Canvas {
            pixels,
            z_buf,
            width,
            height,
        }
    }

    pub fn set(&mut self, x: usize, y: usize, col: u32) {
        assert!(y < self.height && x < self.width);
        self.pixels[self.width * y + x] = col;
    }

    pub fn set_z(&mut self, x: usize, y: usize, z: f32) {
        assert!(y < self.height && x < self.width);
        self.z_buf[self.width * y + x] = z;
    }

    pub fn get(&self, x: usize, y: usize) -> u32 {
        assert!(y < self.height && x < self.width);
        self.pixels[self.width * y + x]
    }

    pub fn get_z(&self, x: usize, y: usize) -> f32 {
        assert!(y < self.height && x < self.width);
        self.z_buf[self.width * y + x]
    }

    pub fn clear(&mut self, col: u32) {
        self.pixels.fill(col);
        self.z_buf.fill(1.0);
    }

    /// # Safety
    ///
    /// Send only buffers where it can be written into safely?
    pub unsafe fn copy(&self, memory: *mut u32) {
        unsafe {
            std::ptr::copy_nonoverlapping(self.pixels.as_ptr(), memory, self.width * self.height);
        }
    }
}
