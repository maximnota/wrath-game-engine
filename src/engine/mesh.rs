use ogl33::*;

use super::buffer::*;


#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tex_coord: [f32; 2],
}

impl Vertex {
    pub const fn new(position: [f32; 3], normal: [f32; 3], tex_coord: [f32; 2]) -> Self {
        Self { position, normal, tex_coord }
    }
}

pub struct Mesh {
    vao: VertexArray,
    _vbo: Buffer,
    _ebo: Buffer,
    index_count: i32,
}

impl Mesh {
    pub fn new(vertices: &[Vertex], indices: &[u32]) -> Result<Self, String> {
        let vao = VertexArray::new().ok_or_else(|| "Couldn't make a VAO".to_string())?;
        vao.bind();

        let vbo = Buffer::new().ok_or_else(|| "Couldn't make the vertex buffer".to_string())?;
        vbo.bind(BufferType::Array);
        buffer_data(BufferType::Array, bytemuck::cast_slice(vertices), GL_STATIC_DRAW);

        let ebo = Buffer::new().ok_or_else(|| "Couldn't make the element buffer".to_string())?;
        ebo.bind(BufferType::ElementArray);
        buffer_data(BufferType::ElementArray, bytemuck::cast_slice(indices), GL_STATIC_DRAW);

        let stride = size_of::<Vertex>();
        vertex_attrib(0, 3, stride, std::mem::offset_of!(Vertex, position));  //position
        vertex_attrib(1, 3, stride, std::mem::offset_of!(Vertex, normal));    //normal
        vertex_attrib(2, 2, stride, std::mem::offset_of!(Vertex, tex_coord)); //texture coordinate

        VertexArray::clear_binding();

        Ok(Self {
            vao,
            _vbo: vbo,
            _ebo: ebo,
            index_count: indices.len().try_into().unwrap(),
        })
    }

    pub fn draw(&self) {
        self.vao.bind();
        unsafe { glDrawElements(GL_TRIANGLES, self.index_count, GL_UNSIGNED_INT, 0 as *const _); }
    }
}
