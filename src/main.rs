//In release builds on Windows, use the "windows" subsystem instead of "console", so that no terminal window
//opens next to the game. Debug builds keep the console so println! output is visible. Ignored on other systems.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//beryllium wraps SDL2, which handles the things each operating system does differently: windows, input and
//creating an OpenGL context.
use beryllium::*;
//ogl33 gives us the raw OpenGL 3.3 functions and constants, which are how we talk to the graphics card.
use ogl33::*;

//import for helper functions
mod helper_funcs;
use helper_funcs::*;

use std::fs;

//Window specifications
//The title is a &str rather than a String because a const must be known at compile time, and a String
//allocates memory at runtime.
const WINDOW_TITLE: &str = "WRATH";
const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;

type Vertex = [f32; 3];
type TexturedVertex = [f32; 8];
type TriIndexes = [u32; 3];

const VERTICES: [TexturedVertex; 4] = [
    [ 0.5,  0.5, 0.0,   1.0, 0.0, 0.0, 1.0, 1.0],
    [ 0.5, -0.5, 0.0,   0.0, 1.0, 0.0, 1.0, 0.0],
    [-0.5, -0.5, 0.0,   0.0, 0.0, 1.0, 0.0, 0.0],
    [-0.5,  0.5, 0.0,   1.0, 1.0, 0.0, 0.0, 1.0], 
];
const INDICES: [TriIndexes; 2] = [[0, 1, 3], [1, 2, 3]];


fn main() {
    println!("Starting the WRATH engine");

    let sdl = Sdl::init(init::InitFlags::EVERYTHING);

    sdl.set_gl_context_major_version(3).unwrap();
    sdl.set_gl_context_minor_version(3).unwrap();
    sdl.set_gl_profile(video::GlProfile::Core).unwrap();

    #[cfg(target_os = "macos")]
    {
        sdl.set_gl_context_flags(video::GlContextFlags::FORWARD_COMPATIBLE).unwrap();
    }

    let win_args = video::CreateWinArgs {
        title: WINDOW_TITLE,
        width: WINDOW_WIDTH,
        height: WINDOW_HEIGHT,
        allow_high_dpi: true,
        borderless: false,
        resizable: false,
    };

    let win = sdl
        .create_gl_window(win_args)
        .expect("Couldn't make a window and context");

    if let Err(e) = win.set_swap_interval(video::GlSwapInterval::Vsync) {
        println!("Couldn't turn on vsync: {e:?}");
    }

    unsafe {
        load_gl_with(|f_name| win.get_proc_address(f_name.cast()));

        clear_color(0.2, 0.3, 0.3, 1.0);

        let vao = VertexArray::new().expect("Couldn't make a VAO");
        vao.bind();

        //Corner positions
        let vbo = Buffer::new().expect("Couldn't make the vertex buffer.");
        vbo.bind(BufferType::Array);
        buffer_data(
            BufferType::Array,
            bytemuck::cast_slice(&VERTICES),
            GL_STATIC_DRAW,
        );

        //Which corners make up each triangle
        let ebo = Buffer::new().expect("Couldn't make the element buffer.");
        ebo.bind(BufferType::ElementArray);
        buffer_data(
            BufferType::ElementArray,
            bytemuck::cast_slice(&INDICES),
            GL_STATIC_DRAW,
        );

        //To the graphics card the buffer is only bytes, so explain how to read each attribute from it.
        //This also links the attributes to the VBO that is bound to Array right now.
        let stride = size_of::<TexturedVertex>();
        vertex_attrib(0, 3, stride, 0);                     //position
        vertex_attrib(1, 3, stride, size_of::<Vertex>());   //color
        vertex_attrib(2, 2, stride, size_of::<[f32; 6]>()); //texture coordinate
    }

    let vert_shader = fs::read_to_string("./shaders/vert_shader.glsl").expect("Failed to load shader source");
    let frag_shader = fs::read_to_string("./shaders/frag_shader.glsl").expect("Failed to load shader source");

    let shader_program = ShaderProgram::from_vert_Frag(&vert_shader, &frag_shader).unwrap();
    shader_program.use_program();

    let texture = Texture::from_png("./textures/brick.png").unwrap();
    texture.bind();

    'main_loop: loop {
        while let Some(event) = sdl.poll_events() {
            match event {
                (events::Event::Quit, _) => break 'main_loop,
                _ => (),
            }
        }

        unsafe {
            glClear(GL_COLOR_BUFFER_BIT);
            glDrawElements(GL_TRIANGLES, 6, GL_UNSIGNED_INT, 0 as *const _);
        }
        win.swap_window();
    }
}
