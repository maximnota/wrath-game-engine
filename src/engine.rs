use ogl33::*;

mod buffer;
mod camera;
mod mesh;
mod model;
mod object;
mod primitives;
mod shader;
mod texture;
mod transform;

#[allow(unused_imports)]
pub use buffer::*;
pub use camera::*;
#[allow(unused_imports)]
pub use mesh::*;
pub use object::*;
pub use primitives::*;
pub use shader::*;
pub use texture::*;
#[allow(unused_imports)]
pub use transform::*;

pub fn clear_color(r: f32, g: f32, b: f32, a: f32) {
    unsafe { glClearColor(r, g, b, a) }
}
