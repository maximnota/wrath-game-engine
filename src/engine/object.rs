use ogl33::*;

use super::mesh::Mesh;
use super::model;
use super::primitives::Primitive;
use super::shader::ShaderProgram;
use super::texture::Texture;
use super::transform::Transform;

/// Where an object's mesh comes from.
pub enum MeshSource<'p> {
    Primitive(Primitive),
    Model(&'p str),
}

pub struct Object<'a> {
    mesh: Mesh,
    shader: &'a ShaderProgram,
    texture: &'a Texture,
    pub transform: Transform,
}
impl<'a> Object<'a> {
    pub fn new(
        source: MeshSource<'_>,
        shader: &'a ShaderProgram,
        texture: &'a Texture,
        transform: Option<Transform>
    ) -> Result<Self, String> {
        let mesh = match source {
            MeshSource::Primitive(primitive) => {
                let (vertices, indices) = primitive.geometry();
                Mesh::new(&vertices, &indices)?
            }
            MeshSource::Model(path) => {
                let (vertices, indices) = model::load_obj(path)?;
                Mesh::new(&vertices, &indices)?
            }
        };

        let transform = transform.unwrap_or_else(Transform::new);

        Ok(Self {
            mesh,
            shader,
            texture,
            transform,
        })
    }

    pub fn draw(&self) {
        self.shader.use_program();
        self.shader.set_mat4(c"model", self.transform.to_mat4());
        unsafe { glActiveTexture(GL_TEXTURE0); }
        self.texture.bind();
        self.mesh.draw();
    }
}
