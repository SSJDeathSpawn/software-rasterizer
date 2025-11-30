pub mod color;
pub mod draw;
pub mod math;
pub mod object;
pub mod view;

use color::Color;
pub use draw::*;
use math::{Mat4, Vec3};

#[derive(Default, Debug, Clone)]
pub struct Canvas {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
}

#[derive(Default, Debug, Clone)]
pub struct Renderer3D {
    pub canvas: Canvas,
    pub depthbuffer: Vec<f32>,

    pub view: Mat4,
    pub proj: Mat4,
}

// #[derive(Default, Debug, Clone)]
// pub struct World {
//     objects: Vec<Object>,
// }

// TODO: Redo the functions to use the new structs Mesh, Object and World. Setup a "pipeline" of
// adding objects to the world and then rendering them at the end of the cycle.

impl Renderer3D {
    pub fn from_canvas(canvas: Canvas) -> Self {
        Self {
            canvas,
            ..Default::default()
        }
    }

    pub fn end_frame(&self) {}
}

#[derive(Debug, Clone, Copy)]
pub struct Point(pub usize, pub usize);

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        let len = width.checked_mul(height).expect("overflow creating canvas");
        let pixels = vec![0u32; len];
        Canvas {
            pixels,
            width,
            height,
        }
    }

    pub fn set(&mut self, x: usize, y: usize, col: u32) {
        assert!(y < self.height && x < self.width);
        self.pixels[self.width * y + x] = col;
    }

    pub fn get(&self, x: usize, y: usize) -> u32 {
        assert!(y < self.height && x < self.width);
        self.pixels[self.width * y + x]
    }

    pub fn clear(&mut self, col: u32) {
        self.pixels.fill(col);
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
