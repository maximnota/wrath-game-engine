use ogl33::*;

use glam::*;

use std::ffi::CStr;



//Make setting the color to when clearing the screen into a safe function
pub fn clear_color(r: f32, g: f32, b: f32, a: f32) {
    unsafe { glClearColor(r, g, b, a) }
}

pub struct VertexArray(pub GLuint);
impl VertexArray {
    pub fn new() -> Option<Self> {
        let mut vao = 0;
        unsafe {glGenVertexArrays(1, &mut vao);}
        if vao != 0 {
            Some(Self(vao))
        } else {
            None
        }
    }

    pub fn bind(&self) {
        unsafe { glBindVertexArray(self.0);}
    }

    pub fn clear_binding() {
        unsafe { glBindVertexArray(0);}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferType {
  Array = GL_ARRAY_BUFFER as isize,
  ElementArray = GL_ELEMENT_ARRAY_BUFFER as isize,
}

pub struct Buffer(pub GLuint);
impl Buffer {
    pub fn new() -> Option<Self> {
        let mut vbo = 0;
        unsafe { glGenBuffers(1, &mut vbo);};
        if vbo != 0 {
            Some(Self(vbo))
        } else {
            None
        }
    }

    pub fn bind(&self, bt: BufferType) {
        unsafe {glBindBuffer(bt as GLenum, self.0);}
    }

    pub fn clear_binding(bt: BufferType) {
        unsafe { glBindBuffer(bt as GLenum, 0)}
    }
}


pub fn buffer_data(bt: BufferType, data: &[u8], usage: GLenum) {
    unsafe {
        glBufferData(
            bt as GLenum, 
            data.len().try_into().unwrap(), 
            data.as_ptr().cast(), 
            usage
        );
    }
}

///Describe one f32 attribute of the vertices in the currently bound Array buffer, and turn it on.
///The currently bound VAO remembers it. stride and offset are in bytes.
pub fn vertex_attrib(index: GLuint, count: GLint, stride: usize, offset: usize) {
    unsafe {
        glVertexAttribPointer(
            index,                      //matches "location = index" in the shader
            count,                      //number of values per vertex
            GL_FLOAT,                   //type of each value (f32)
            GL_FALSE,                   //don't normalize (only matters for integer data)
            stride.try_into().unwrap(), //bytes from one vertex to the next
            offset as *const _,         //where the attribute starts within the vertex
        );
        //Attributes are off by default, so without this the shader wouldn't read from the buffer.
        glEnableVertexAttribArray(index);
    }
}

pub enum ShaderType {
    Vertex = GL_VERTEX_SHADER as isize,
    Fragment = GL_FRAGMENT_SHADER as isize,
}

pub struct Shader(pub GLuint);
impl Shader {
    pub fn new(st: ShaderType) -> Option<Self> {
        let shader = unsafe { glCreateShader(st as GLenum)};
        if shader != 0{
            Some(Self(shader))
        } else {
            None
        }
    }

    pub fn set_source(&self, src:&str) {
        unsafe {
            glShaderSource(
                self.0, 
                1, 
                &(src.as_bytes().as_ptr().cast()), 
                &(src.len().try_into().unwrap())
            );
        }
    }

    pub fn compile(&self) {
        unsafe { glCompileShader(self.0); }
    }

    pub fn compilation_success(&self) -> bool {
        let mut compiled = 0;
        unsafe { glGetShaderiv(self.0, GL_COMPILE_STATUS, &mut compiled); }
        compiled == i32::from(GL_TRUE)
    }

    pub fn info_log(&self) -> String {
        let mut needed_len = 0;
        unsafe { glGetShaderiv(self.0, GL_INFO_LOG_LENGTH, &mut needed_len) }
        let mut v: Vec<u8> = Vec::with_capacity(needed_len.try_into().unwrap());
        let mut len_written = 0_i32;
        unsafe {
            glGetShaderInfoLog(
                self.0, 
                v.capacity().try_into().unwrap(), 
                &mut len_written, 
                v.as_mut_ptr().cast()
            );
            v.set_len(len_written.try_into().unwrap());
        }
        String::from_utf8_lossy(&v).into_owned()
    }

    pub fn delete(self) {
        unsafe { glDeleteShader(self.0);};
    }

    pub fn from_source(st: ShaderType, source: &str) -> Result<Self, String> {
        let id = Self::new(st)
            .ok_or_else(|| "Couldn't allocate new shader".to_string())?;

        id.set_source(source);
        id.compile();

        if id.compilation_success() {
            Ok(id)
        } else {
            let out = id.info_log();
            id.delete();
            Err(out)
        }
    }
}

pub struct ShaderProgram(pub GLuint);
impl ShaderProgram {
    pub fn new() -> Option<Self> {
        let prog = unsafe { glCreateProgram() };
        if prog != 0 {
            Some(Self(prog))
        } else {
            None
        }
    }

    pub fn attach_shader(&self, shader:&Shader) {
        unsafe {
            glAttachShader(self.0, shader.0);
        }
    }

    pub fn link_program(&self) {
        unsafe { glLinkProgram(self.0);};
    }

    pub fn link_success(&self) -> bool {
        let mut success = 0;
        unsafe { glGetProgramiv(
            self.0, 
            GL_LINK_STATUS, 
            &mut success
        );};
        success == i32::from(GL_TRUE)
    }

    pub fn use_program(&self) {
        unsafe { glUseProgram(self.0) };
    }


    ///Get the uniform variable location for changing the variable throughout the runtime.
    pub fn uniform_location(&self, name:&std::ffi::CStr) -> Option<GLint> {
        let location = unsafe {
            glGetUniformLocation(
                self.0, 
                name.as_ptr().cast()
            )
        };
        if location != -1 { Some(location) } else {None}
    }

    pub fn set_mat4(&self, name: &'static CStr, val: Mat4) {
        let uniform_location = self.uniform_location(name).unwrap();
        unsafe {glUniformMatrix4fv(uniform_location, 1, GL_FALSE, val.to_cols_array().as_ptr());}
    }

    pub fn info_log(&self) -> String {
        let mut needed_len = 0;
        unsafe { glGetProgramiv(
            self.0, 
            GL_INFO_LOG_LENGTH, 
            &mut needed_len
        );};

        let mut v: Vec<u8> = Vec::with_capacity(needed_len.try_into().unwrap());
        let mut len_written = 0_i32;

        unsafe {
            glGetProgramInfoLog(
                self.0, 
                v.capacity().try_into().unwrap(), 
                &mut len_written, 
                v.as_mut_ptr().cast()
            );
            v.set_len(len_written.try_into().unwrap());
        };

        String::from_utf8_lossy(&v).into_owned()
    }

    pub fn delete(self) {
        unsafe { glDeleteProgram(self.0);}
    }

    pub fn from_vert_Frag(vert: &str, frag: &str) -> Result<Self, String> {
        let p = Self::new()
            .ok_or_else(|| "Couldn't allocate a program".to_string())?;
        let v = Shader::from_source(ShaderType::Vertex, vert)
            .map_err(|e| format!("Vertex Compile Error: {}", e))?;
        let f = Shader::from_source(ShaderType::Fragment, frag)
            .map_err(|e| format!("Fragment Compile Error: {}", e))?;

        p.attach_shader(&v);
        p.attach_shader(&f);

        p.link_program();

        v.delete();
        f.delete();

        if p.link_success() {
            Ok(p)
        } else{
            let out = format!("Program Link Error: {}", p.info_log());
            p.delete();
            Err(out)
        }
    }
}

pub struct Texture(pub GLuint);
impl Texture {
    pub fn new() -> Option<Self> {
        let mut texture = 0;
        unsafe { glGenTextures(1, &mut texture); };
        if texture != 0 { Some(Self(texture)) }
        else {None}
    }

    pub fn bind(&self) {
        unsafe { glBindTexture(GL_TEXTURE_2D, self.0); }
    }

    pub fn from_png(path: &str) -> Result<Self, String> {
        let file = std::fs::File::open(path)
            .map_err(|e| format!("Couldn't open path {path}: {e}"))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(
            png::Transformations::normalize_to_color8()|
            png::Transformations::ALPHA
        );

        let mut reader = decoder.read_info()
            .map_err(|e| format!("Couldn't decode path {path}: {e}"))?;

        let size = reader.output_buffer_size()
            .ok_or_else(|| format!("{path} is too large"))?;

        let mut pixels = vec![0; size];

        let info = reader.next_frame(&mut pixels)
            .map_err(|e| format!("Couldn't decode {path}: {e}"))?;

        if info.color_type != png::ColorType::Rgba {
            return Err(format!("{path} must be a color PNG, not grayscale"))
        }

        let flipped: Vec<u8> = pixels[..info.buffer_size()]
            .chunks_exact(info.line_size)
            .rev()
            .flatten()
            .copied()
            .collect();

        let texture = Self::new()
            .ok_or_else(|| "Couldn't make a texture".to_string())?;
        texture.bind();

        unsafe {
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT as GLint);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT as GLint);

            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR as GLint);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR as GLint);

            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA as GLint,
                info.width.try_into().unwrap(),
                info.height.try_into().unwrap(),
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                flipped.as_ptr().cast(),
            );
            glGenerateMipmap(GL_TEXTURE_2D);
        }

        Ok(texture)

    }
}

pub struct Transform{
    pub position: Vec3, 
    pub rotation: Quat, 
    pub scale: Vec3
}
impl Transform {
    pub fn new() -> Transform {
        Transform { position: Vec3 { x: 0.0, y: 0.0, z: 0.0 }, rotation: Quat::IDENTITY, scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 } }
    }
    pub fn to_mat4(&self) -> Mat4{
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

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
