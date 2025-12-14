use crate::{
    color::Color,
    math::{Mat3, Mat4, Vec3, Vec4},
};

#[derive(Debug, Clone)]
pub struct Object {
    pub mesh: Mesh,
    pub transform: Transform,
    pub material: Color,
}

#[derive(Default, Debug, Clone)]
pub struct Camera {
    pub proj: Mat4,
    pub view: Mat4,
}

#[derive(Default, Debug, Clone)]
pub struct World {
    pub camera: Camera,
    pub objects: Vec<Object>,
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<[usize; 3]>,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Rotation,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Vertex {
    pub position: Vec3,
    pub colour: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct Rotation {
    inner: Mat3,
}

impl Default for Rotation {
    fn default() -> Self {
        Rotation {
            inner: Mat3::new([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]),
        }
    }
}

impl Rotation {
    pub fn new(dir: Vec3, angle: f32) -> Self {
        let unit = dir.norm();
        let half_angle = angle / 2.;
        let half_cos = half_angle.cos();
        let half_sin = half_angle.sin();

        // Unit Quaternion
        let u = Vec4::new(
            half_sin * unit.x,
            half_sin * unit.y,
            half_sin * unit.z,
            half_cos,
        );

        let r = u.w;
        let [i, j, k] = [u.x, u.y, u.z];

        let diag = |a, b| 1. - 2. * (a * a + b * b);

        let others_plus = |a, b, c, d| 2. * (a * b + c * d);

        let others_minus = |a, b, c, d| 2. * (a * b - c * d);

        Self {
            inner: Mat3::new([
                [
                    diag(j, k),
                    others_minus(i, j, k, r),
                    others_plus(i, k, j, r),
                ],
                [
                    others_plus(i, j, k, r),
                    diag(i, k),
                    others_minus(j, k, i, r),
                ],
                [
                    others_minus(i, k, j, r),
                    others_plus(j, k, i, r),
                    diag(i, j),
                ],
            ]),
        }
    }

    pub fn to_mat(&self) -> Mat3 {
        self.inner
    }
}
