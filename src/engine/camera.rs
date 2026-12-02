use glam::*;

pub struct Camera {
    pub position: Vec3,
    pub front: Vec3,
    pub up: Vec3,
    pub yaw: f32,
    /// Up/down look angle in degrees. Keep it between -89 and 89.
    pub pitch: f32,
    /// Units per second.
    pub speed: f32,
    /// Degrees of turn per pixel of mouse movement.
    pub sensitivity: f32,
    /// Vertical field of view in degrees.
    pub fov: f32
}

impl Camera {
    pub fn new(position: Vec3) -> Camera {
        Camera {
            position,
            front: Vec3::new(0.0, 0.0, -1.0),
            up: Vec3::Y,
            yaw: -90.0,
            pitch: 0.0,
            speed: 2.5,
            sensitivity: 0.1,
            fov: 45.0,
        }
    }

    pub fn view_matrix(&self) -> Mat4{
        glam::camera::rh::view::look_at_mat4(self.position, self.position + self.front, self.up)
    }

    pub fn update_front(&mut self) {
        let yaw = self.yaw.to_radians();
        let pitch = self.pitch.to_radians();
        self.front = Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        ).normalize();
    }
}
