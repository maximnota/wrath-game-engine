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

//Import for time based controls
use std::time::Instant;


//Window specifications
//The title is a &str rather than a String because a const must be known at compile time, and a String
//allocates memory at runtime.
const WINDOW_TITLE: &str = "WRATH";
const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;

type Vertex = [f32; 3];
type ColoredVertex = [f32; 6];
type TriIndexes = [u32; 3];

const VERTICES: [ColoredVertex; 4] = [
    // x     y    z      r    g    b
    [ 0.5,  0.5, 0.0,   1.0, 0.0, 0.0], // top right: red
    [ 0.5, -0.5, 0.0,   0.0, 1.0, 0.0], // bottom right: green
    [-0.5, -0.5, 0.0,   0.0, 0.0, 1.0], // bottom left: blue
    [-0.5,  0.5, 0.0,   1.0, 1.0, 0.0], // top left: yellow
];
const INDICES: [TriIndexes; 2] = [[0, 1, 3], [1, 2, 3]];


const VERT_SHADER: &str =
r#"#version 330 core
layout (location = 0) in vec3 pos;
layout (location = 1) in vec3 color;

out vec3 vertex_color;

void main() {
    gl_Position = vec4(pos, 1.0);
    vertex_color = color;
}
"#;

//The fragment shader runs for every pixel the triangle covers, and its job is to output that pixel's color.
//The color is red, green, blue, alpha, each from 0.0 to 1.0. This one makes everything orange.
// const FRAG_SHADER: &str = 
// r#"#version 330 core
// out vec4 final_color;

// void main() {
//     final_color = vec4(1.0, 0.5, 0.2, 1.0);
// }
// "#;


const FRAG_SHADER: &str =
r#"#version 330 core
in vec3 vertex_color;

out vec4 final_color;

void main() {
    final_color = vec4(vertex_color, 1.0);
}
"#;


// const CHANGING_FRAG_SHADER: &str = 
// r#"#version 330 core
// out vec4 final_color;

// uniform vec4 changing_color;

// void main() {
//     final_color = changing_color;
// }
// "#;

fn main() {
    println!("Starting the WRATH engine");

    //Start SDL. This value must stay alive as long as we use SDL, because SDL shuts down when it is dropped.
    let sdl = Sdl::init(init::InitFlags::EVERYTHING);

    //Describe the OpenGL context we want. A context holds all of OpenGL's state for our window.
    //These must be set BEFORE creating the window, because the context is created together with it.
    //We ask for 3.3 because that is the version our shaders and ogl33 are made for.
    sdl.set_gl_context_major_version(3).unwrap();
    sdl.set_gl_context_minor_version(3).unwrap();
    //The Core profile leaves out the old, deprecated parts of OpenGL.
    sdl.set_gl_profile(video::GlProfile::Core).unwrap();

    //macOS only gives out modern OpenGL contexts that are forward compatible, meaning that deprecated features
    //are fully removed. cfg means this block is only compiled when building for macOS.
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

    //Create the window and its OpenGL context. Both are destroyed when win is dropped at the end of main, so
    //the window only stays open for as long as main keeps running.
    let win = sdl
        .create_gl_window(win_args)
        .expect("Couldn't make a window and context");

    //Vsync makes swap_window wait for the screen's next refresh. This prevents tearing and normally stops the
    //main loop from running as fast as it can. We can still run without it, so a failure is only printed.
    if let Err(e) = win.set_swap_interval(video::GlSwapInterval::Vsync) {
        println!("Couldn't turn on vsync: {e:?}");
    }

    unsafe {
        load_gl_with(|f_name| win.get_proc_address(f_name.cast()));

        //The color that glClear fills the window with. This only stores it, so nothing is drawn yet.
        clear_color(0.2, 0.3, 0.3, 1.0);

        //---------- Send the triangle to the graphics card ----------
        //OpenGL works as a state machine: you "bind" an object to make it the current one, and the functions
        //that follow act on whatever is currently bound.

        //A Vertex Array Object (VAO) remembers how vertex data is laid out and which buffers it comes from.
        //glGenVertexArrays writes the new object's id into vao. Ids are never 0, so 0 means it failed.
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

        //To the graphics card the buffer is only bytes, so explain how to read attribute 0 (pos) from it.
        //This also links the attribute to the VBO that is bound to Array right now.
        glVertexAttribPointer(
            0,                                       //attribute index, matches "location = 0" in the shader
            3,                                       //number of values per vertex: x, y, z
            GL_FLOAT,                                //type of each value (f32)
            GL_FALSE,                                //don't normalize (only matters for integer data)
            size_of::<ColoredVertex>().try_into().unwrap(), //stride: bytes from one vertex to the next
            0 as *const _,                           //offset of the attribute within the vertex
        );

        //Attributes are off by default, so without this the shader wouldn't read from the buffer.
        glEnableVertexAttribArray(0);

        glVertexAttribPointer(
            1, 
            3, 
            GL_FLOAT, 
            GL_FALSE, 
            size_of::<ColoredVertex>().try_into().unwrap(), 
            size_of::<Vertex>() as *const _,
        );

        glEnableVertexAttribArray(1);
    }

    let shader_program = ShaderProgram::from_vert_Frag(VERT_SHADER, FRAG_SHADER).unwrap();
    shader_program.use_program();

    // let color_location = shader_program
    //     .uniform_location(c"changing_color")
    //     .expect("Couldn't find the changing_color uniform");

    let start_time_val = Instant::now();


    'main_loop: loop {
        while let Some(event) = sdl.poll_events() {
            match event {
                (events::Event::Quit, _) => break 'main_loop,
                _ => (),
            }
        }

        unsafe {
            // let time = start_time_val.elapsed().as_secs_f32();
            // let green = time.sin() / 2.0 + 0.5;

            glClear(GL_COLOR_BUFFER_BIT);
            // glUniform4f(color_location, 0.0, green, 0.0, 1.0);
            glDrawElements(GL_TRIANGLES, 6, GL_UNSIGNED_INT, 0 as *const _);
        }
        win.swap_window();
    }
}
