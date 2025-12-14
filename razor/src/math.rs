use std::ops::{Add, Div, Mul, Sub};

pub trait Cross<Rhs = Self> {
    type Output;
    fn cross(&self, rhs: Rhs) -> Self::Output;
}

pub trait Dot<Rhs = Self> {
    type Output;
    fn dot(&self, rhs: Rhs) -> Self::Output;
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Add for Vec3 {
    fn add(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }

    type Output = Vec3;
}

impl Mul<f32> for Vec3 {
    fn mul(self, rhs: f32) -> Self::Output {
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }

    type Output = Vec3;
}

impl Div<f32> for Vec3 {
    fn div(self, rhs: f32) -> Self::Output {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }

    type Output = Vec3;
}

impl Cross for Vec3 {
    type Output = Self;
    fn cross(&self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }
}

impl Dot for Vec3 {
    type Output = f32;
    fn dot(&self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn norm(&self) -> Self {
        let sum = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        Self {
            x: self.x / sum,
            y: self.y / sum,
            z: self.z / sum,
        }
    }

    pub fn extend_vec4(&self, w: f32) -> Vec4 {
        Vec4 {
            x: self.x,
            y: self.y,
            z: self.z,
            w,
        }
    }
}

impl Mul<Vec3> for f32 {
    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self * rhs.x,
            y: self * rhs.y,
            z: self * rhs.z,
        }
    }

    type Output = Vec3;
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Mat3 {
    inner: [[f32; 3]; 3],
}

impl Mat3 {
    pub fn new(rows: [[f32; 3]; 3]) -> Self {
        Mat3 { inner: rows }
    }
}

impl Mul for Mat3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let a = self.inner;
        let b = rhs.inner;

        let mut r = [[0.0; 3]; 3];

        for i in 0..3 {
            for j in 0..3 {
                r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
            }
        }

        Self { inner: r }
    }
}

impl Mul<Vec3> for Mat3 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        let m = self.inner;

        Vec3 {
            x: rhs.x * m[0][0] + rhs.y * m[0][1] + rhs.z * m[0][2],
            y: rhs.x * m[1][0] + rhs.y * m[1][1] + rhs.z * m[1][2],
            z: rhs.x * m[2][0] + rhs.y * m[2][1] + rhs.z * m[2][2],
        }
    }
}

impl Mul<&Vec3> for Mat3 {
    type Output = Vec3;

    fn mul(self, rhs: &Vec3) -> Self::Output {
        let m = self.inner;

        Vec3 {
            x: rhs.x * m[0][0] + rhs.y * m[0][1] + rhs.z * m[0][2],
            y: rhs.x * m[1][0] + rhs.y * m[1][1] + rhs.z * m[1][2],
            z: rhs.x * m[2][0] + rhs.y * m[2][1] + rhs.z * m[2][2],
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Add for Vec4 {
    fn add(self, rhs: Self) -> Self::Output {
        Vec4 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
            w: self.w + rhs.w,
        }
    }

    type Output = Vec4;
}

impl Sub for Vec4 {
    fn sub(self, rhs: Self) -> Self::Output {
        Vec4 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
            w: self.w - rhs.w,
        }
    }

    type Output = Vec4;
}

impl Mul<f32> for Vec4 {
    type Output = Vec4;
    fn mul(self, rhs: f32) -> Self::Output {
        Vec4 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
            w: self.w * rhs,
        }
    }
}

impl Dot for Vec4 {
    type Output = f32;
    fn dot(&self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }
}

impl Vec4 {
    pub fn norm(&self) -> Self {
        let sum = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        Self {
            x: self.x / sum,
            y: self.y / sum,
            z: self.z / sum,
            w: self.w / sum,
        }
    }

    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

impl Mul<Vec4> for f32 {
    fn mul(self, rhs: Vec4) -> Self::Output {
        Vec4 {
            x: self * rhs.x,
            y: self * rhs.y,
            z: self * rhs.z,
            w: self * rhs.w,
        }
    }
    type Output = Vec4;
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Mat4 {
    inner: [[f32; 4]; 4],
}

impl Mat4 {
    pub fn new(rows: [[f32; 4]; 4]) -> Self {
        Mat4 { inner: rows }
    }

    pub fn identity() -> Self {
        Mat4 {
            inner: [
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ],
        }
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let a = self.inner;
        let b = rhs.inner;

        let mut r = [[0.0; 4]; 4];

        for i in 0..4 {
            for j in 0..4 {
                r[i][j] =
                    a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + a[i][3] * b[3][j];
            }
        }

        Self { inner: r }
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;

    fn mul(self, rhs: Vec4) -> Self::Output {
        let m = self.inner;

        Vec4 {
            x: rhs.x * m[0][0] + rhs.y * m[0][1] + rhs.z * m[0][2] + rhs.w * m[0][3],
            y: rhs.x * m[1][0] + rhs.y * m[1][1] + rhs.z * m[1][2] + rhs.w * m[1][3],
            z: rhs.x * m[2][0] + rhs.y * m[2][1] + rhs.z * m[2][2] + rhs.w * m[2][3],
            w: rhs.x * m[3][0] + rhs.y * m[3][1] + rhs.z * m[3][2] + rhs.w * m[3][3],
        }
    }
}

impl Mul<&Vec4> for Mat4 {
    type Output = Vec4;

    fn mul(self, rhs: &Vec4) -> Self::Output {
        let m = self.inner;

        Vec4 {
            x: rhs.x * m[0][0] + rhs.y * m[0][1] + rhs.z * m[0][2] + rhs.w * m[0][3],
            y: rhs.x * m[1][0] + rhs.y * m[1][1] + rhs.z * m[1][2] + rhs.w * m[1][3],
            z: rhs.x * m[2][0] + rhs.y * m[2][1] + rhs.z * m[2][2] + rhs.w * m[2][3],
            w: rhs.x * m[3][0] + rhs.y * m[3][1] + rhs.z * m[3][2] + rhs.w * m[3][3],
        }
    }
}

pub mod consts {
    use super::Vec3;

    pub const RIGHT: Vec3 = Vec3 {
        x: 1.,
        y: 0.,
        z: 0.,
    };

    pub const LEFT: Vec3 = Vec3 {
        x: -1.,
        y: 0.,
        z: 0.,
    };

    pub const DOWN: Vec3 = Vec3 {
        x: 0.,
        y: -1.,
        z: 0.,
    };

    pub const UP: Vec3 = Vec3 {
        x: 0.,
        y: 1.,
        z: 0.,
    };

    pub const FORWARD: Vec3 = Vec3 {
        x: 0.,
        y: 0.,
        z: -1.,
    };

    pub const BACKWARD: Vec3 = Vec3 {
        x: 0.,
        y: 0.,
        z: 1.,
    };
}
