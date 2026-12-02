use ogl33::*;

use super::buffer::*;
use super::shader::ShaderProgram;
use super::texture::Texture;
use super::transform::Transform;

pub type TexturedVertex = [f32; 8];
pub type TriIndexes = [u32; 3];


pub struct Object<'a> {
    vao: VertexArray,
    _vbo: Buffer,
    _ebo: Buffer,
    index_count: i32,
    shader: &'a ShaderProgram,
    texture: &'a Texture,
    pub transform: Transform,
}
impl<'a> Object<'a> {
    pub fn new(
        vertices: &[TexturedVertex],
        indices: &[TriIndexes],
        shader: &'a ShaderProgram,
        texture: &'a Texture,
        transform: Option<Transform>
    ) -> Result<Self, String> {
        let vao = VertexArray::new().ok_or_else(|| "Couldn't make a VAO".to_string())?;
        vao.bind();

        let vbo = Buffer::new().ok_or_else(|| "Couldn't make the vertex buffer".to_string())?;
        vbo.bind(BufferType::Array);
        buffer_data(BufferType::Array, bytemuck::cast_slice(vertices), GL_STATIC_DRAW);

        let ebo = Buffer::new().ok_or_else(|| "Couldn't make the element buffer".to_string())?;
        ebo.bind(BufferType::ElementArray);
        buffer_data(BufferType::ElementArray, bytemuck::cast_slice(indices), GL_STATIC_DRAW);

        let stride = size_of::<TexturedVertex>();
        vertex_attrib(0, 3, stride, 0);                     //position
        vertex_attrib(1, 3, stride, size_of::<[f32; 3]>()); //color
        vertex_attrib(2, 2, stride, size_of::<[f32; 6]>()); //texture coordinate

        VertexArray::clear_binding();

        let transform = transform.unwrap_or_else(Transform::new);

        Ok(Self {
            vao,
            _vbo: vbo,
            _ebo: ebo,
            index_count: (indices.len() * 3).try_into().unwrap(),
            shader,
            texture,
            transform,
        })
    }

    pub fn draw(&self) {
        self.shader.use_program();
        self.shader.set_mat4(c"model", self.transform.to_mat4());
        self.vao.bind();
        unsafe { glActiveTexture(GL_TEXTURE0); } //hook 0, which the_texture reads from
        self.texture.bind();
        unsafe { glDrawElements(GL_TRIANGLES, self.index_count, GL_UNSIGNED_INT, 0 as *const _); }
    }
}
