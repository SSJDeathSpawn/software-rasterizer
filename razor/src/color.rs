use itertools::Itertools;

#[derive(Default, Clone, Copy, Debug)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn mix<const T: usize>(colors: [Color; T], weights: [f32; T]) -> Self {
        let sum: f32 = weights.iter().sum();
        let norm_weights: [f32; T] = weights
            .into_iter()
            .map(|weight| weight / sum)
            .collect_array()
            .unwrap();
        let mut r = 0.;
        let mut g = 0.;
        let mut b = 0.;
        let mut a = 0.;
        for (w, c) in norm_weights.iter().zip(colors) {
            let a_norm = c.a as f32 / 255.;
            r += w * a_norm * c.r as f32;
            g += w * a_norm * c.g as f32;
            b += w * a_norm * c.b as f32;
            a += w * a_norm;
        }

        if a > 0. {
            r /= a;
            g /= a;
            b /= a;
        }

        let a_byte = (a * 255.).clamp(0., 255.);
        Color::new(r as u8, g as u8, b as u8, a_byte as u8)
    }

    pub fn blend(src: Self, dest: Self) -> Self {
        let a = src.a as f32 / 255.;
        let dest_a = dest.a as f32 / 255.;

        let r = a * src.r as f32 / 255.;
        let g = a * src.g as f32 / 255.;
        let b = a * src.b as f32 / 255.;

        let dest_r = (1. - a) * dest.r as f32 / 255.;
        let dest_g = (1. - a) * dest.g as f32 / 255.;
        let dest_b = (1. - a) * dest.b as f32 / 255.;

        let res_r = (r + dest_r) * 255.;
        let res_g = (g + dest_g) * 255.;
        let res_b = (b + dest_b) * 255.;

        let res_a = (a + (1. - a) * dest_a) * 255.;

        Color {
            r: res_r as u8,
            g: res_g as u8,
            b: res_b as u8,
            a: res_a as u8,
        }
    }

    pub fn as_rgba(&self) -> u32 {
        (self.r as u32) << 24 | (self.g as u32) << 16 | (self.b as u32) << 8 | self.a as u32
    }

    pub fn as_brga(&self) -> u32 {
        (self.b as u32) << 24 | (self.r as u32) << 16 | (self.g as u32) << 8 | self.a as u32
    }

    pub fn as_argb(&self) -> u32 {
        (self.a as u32) << 24 | (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    pub fn as_rgb(&self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    pub fn from_rgba(rgba: &u32) -> Self {
        Self {
            r: ((rgba >> 24) & 0xFF) as u8,
            g: ((rgba >> 16) & 0xFF) as u8,
            b: ((rgba >> 8) & 0xFF) as u8,
            a: (rgba & 0xFF) as u8,
        }
    }

    pub fn from_argb(argb: &u32) -> Self {
        Self {
            a: ((argb >> 24) & 0xFF) as u8,
            r: ((argb >> 16) & 0xFF) as u8,
            g: ((argb >> 8) & 0xFF) as u8,
            b: (argb & 0xFF) as u8,
        }
    }
}
