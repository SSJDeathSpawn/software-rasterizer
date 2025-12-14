use crate::math::Mat4;

pub fn perspective_proj(
    near_plane: f32,
    far_plane: f32,
    aspect_ratio: f32,
    vertical_fov: f32,
) -> Mat4 {
    Mat4::new([
        [1. / (aspect_ratio * (vertical_fov / 2.).tan()), 0., 0., 0.],
        [0., 1. / (vertical_fov / 2.).tan(), 0., 0.],
        [
            0.,
            0.,
            (near_plane + far_plane) / (near_plane - far_plane),
            (2. * near_plane * far_plane) / (near_plane - far_plane),
        ],
        [0., 0., -1., 0.],
    ])
}
pub fn perspective_proj_new(
    near_plane: f32,
    far_plane: f32,
    aspect_ratio: f32,
    vertical_fov: f32,
) -> Mat4 {
    Mat4::new([
        [
            -1. / (2. * aspect_ratio * (vertical_fov / 2.).tan()),
            0.,
            -1. / 2.,
            0.,
        ],
        [0., 1. / (2. * (vertical_fov / 2.).tan()), -1. / 2., 0.],
        [
            0.,
            0.,
            (far_plane) / (near_plane - far_plane),
            (near_plane * far_plane) / (near_plane - far_plane),
        ],
        [0., 0., -1., 0.],
    ])
}

pub fn rot_mat(angle: f32) -> Mat4 {
    Mat4::new([
        [angle.cos(), 0., angle.sin(), 0.],
        [0., 1., 0., 0.],
        [-(angle.sin()), 0., angle.cos(), 0.],
        [0., 0., 0., 1.],
    ])
}
