#![allow(dead_code, unused_variables)]
use render_engine::Vec3;

#[derive(Debug)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Transform {
    pub fn zero() -> Transform {
        Transform {
            position: (Vec3::new(0.0, 0.0, 0.0)),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(0.0, 0.0, 0.0),
        }
    }

    pub fn translate(&mut self, x: f32, y: f32, z: f32) {
        self.position.x += x;
        self.position.y += y;
        self.position.z += z;
    }

    pub fn translate_vec3(&mut self, pos: Vec3) {
        self.position += pos;
    }
}
