use ogl33::*;

use super::mesh::Mesh;
use super::model;
use super::primitives::Primitive;
use super::shader::ShaderProgram;
use super::texture::Texture;
use super::transform::Transform;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObjectId(pub(crate) usize);

pub enum MeshSource<'p> {
    Primitive(Primitive),
    Model(&'p str),
}

impl From<Primitive> for MeshSource<'static> {
    fn from(primitive: Primitive) -> Self {
        MeshSource::Primitive(primitive)
    }
}

impl<'p> From<&'p str> for MeshSource<'p> {
    fn from(path: &'p str) -> Self {
        MeshSource::Model(path)
    }
}

pub struct Object {
    mesh: Mesh,
    pub shader: ShaderId,
    pub texture: TextureId,
    pub transform: Transform,
    pub visible: bool,
}
impl Object {
    pub fn new(
        source: MeshSource<'_>,
        shader: ShaderId,
        texture: TextureId,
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
            visible: true,
        })
    }

    pub fn draw(&self, shader: &ShaderProgram, texture: &Texture) {
        shader.use_program();
        shader.set_mat4(c"model", self.transform.to_mat4());
        unsafe { glActiveTexture(GL_TEXTURE0); } //hook 0, which the_texture reads from
        texture.bind();
        self.mesh.draw();
    }
}
