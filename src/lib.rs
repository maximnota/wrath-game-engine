#![allow(dead_code, unused_imports)]

use ogl33::*;

mod app;
mod buffer;
mod camera;
mod input;
mod mesh;
mod model;
mod object;
mod primitives;
mod shader;
mod texture;
mod transform;
mod sound;
mod particles;
mod text;
mod assets;

pub use app::*;
pub use buffer::*;
pub use camera::*;
pub use input::*;
pub use mesh::*;
pub use object::*;
pub use primitives::*;
pub use shader::*;
pub use texture::*;
pub use transform::*;
pub use sound::*;
pub use particles::*;
pub use text::*;
pub use assets::*;

pub fn clear_color(r: f32, g: f32, b: f32, a: f32) {
    unsafe { glClearColor(r, g, b, a) }
}
