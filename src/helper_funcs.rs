use ogl33::*;

use std::fs;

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

/// The types of buffer object that you can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferType {
  /// Array Buffers holds arrays of vertex data for drawing.
  Array = GL_ARRAY_BUFFER as isize,
  /// Element Array Buffers hold indexes of what vertexes to use for drawing.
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