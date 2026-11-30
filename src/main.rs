//In release builds on Windows, use the "windows" subsystem instead of "console", so that no terminal window
//opens next to the game. Debug builds keep the console so println! output is visible. Ignored on other systems.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//beryllium wraps SDL2, which handles the things each operating system does differently: windows, input and
//creating an OpenGL context.
use beryllium::*;
//ogl33 gives us the raw OpenGL 3.3 functions and constants, which are how we talk to the graphics card.
use ogl33::{
    GL_ARRAY_BUFFER, GL_COLOR_BUFFER_BIT, GL_COMPILE_STATUS, GL_ELEMENT_ARRAY_BUFFER, GL_FALSE, GL_FLOAT, GL_FRAGMENT_SHADER, GL_LINK_STATUS, GL_STATIC_DRAW, GL_TRIANGLES, GL_VERTEX_SHADER, GLuint, glAttachShader, glBindBuffer, glBindVertexArray, glBufferData, glClear, glClearColor, glCompileShader, glCreateProgram, glCreateShader, glDeleteShader, glDrawArrays, glEnableVertexAttribArray, glGenBuffers, glGenVertexArrays, glGetProgramInfoLog, glGetProgramiv, glGetShaderInfoLog, glGetShaderiv, glLinkProgram, glShaderSource, glUseProgram, glVertexAttribPointer, load_gl_with,
};

//import for helper functions
mod helper_funcs;
use helper_funcs::*;


//Window specifications
//The title is a &str rather than a String because a const must be known at compile time, and a String
//allocates memory at runtime.
const WINDOW_TITLE: &str = "WRATH";
const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;

//One vertex (corner) of a shape: its x, y and z position.
type Vertex = [f32; 3];

//The three corners of the triangle, in "normalized device coordinates". These don't depend on the window's
//size in pixels: x goes from -1 (left) to 1 (right), y from -1 (bottom) to 1 (top), and (0, 0) is the center.
const VERTICES: [Vertex; 3] = [
    [-0.5, -0.5, 0.0], //bottom left
    [0.5, -0.5, 0.0],  //bottom right
    [0.0, 0.5, 0.0],   //top middle
];
//Shaders are small programs that run on the graphics card. They are written in GLSL and compiled by the
//graphics driver while our program is running, which is why they are stored here as plain text.
//The "#version" line must come first in the source. "330 core" means the GLSL that goes with OpenGL 3.3.

//The vertex shader runs once per vertex, and its job is to output where that vertex goes on screen.
// - "layout (location = 0)" makes pos read from vertex attribute 0, which we describe further down.
// - gl_Position is a built-in output. Its 4th value (w) is used for perspective, and 1.0 means no perspective.
const VERT_SHADER: &str = r#"#version 330 core
layout (location = 0) in vec3 pos;

void main() {
    gl_Position = vec4(pos.x, pos.y, pos.z, 1.0);
}
"#;

//The fragment shader runs for every pixel the triangle covers, and its job is to output that pixel's color.
//The color is red, green, blue, alpha, each from 0.0 to 1.0. This one makes everything orange.
const FRAG_SHADER: &str = r#"#version 330 core
out vec4 final_color;

void main() {
    final_color = vec4(1.0, 0.5, 0.2, 1.0);
}
"#;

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

    //OpenGL functions are "unsafe" because Rust can't check them. It is up to us to pass valid pointers and
    //sizes, and to have a working context.
    unsafe {
        //---------- Load OpenGL ----------

        //OpenGL functions live in the graphics driver, so their addresses have to be looked up at runtime.
        //load_gl_with calls our closure with the name of each function, and SDL finds its address.
        //This must happen before any other gl function is called.
        //.cast() is needed because ogl33 and beryllium use different pointer types for the name.
        load_gl_with(|f_name| win.get_proc_address(f_name.cast()));

        //The color that glClear fills the window with. This only stores it, so nothing is drawn yet.
        clear_color(0.2, 0.3, 0.3, 1.0);

        //---------- Send the triangle to the graphics card ----------
        //OpenGL works as a state machine: you "bind" an object to make it the current one, and the functions
        //that follow act on whatever is currently bound.

        //A Vertex Array Object (VAO) remembers how vertex data is laid out and which buffers it comes from.
        //glGenVertexArrays writes the new object's id into vao. Ids are never 0, so 0 means it failed.
        let mut vao = VertexArray::new().expect("Couldn't make a VAO");
        vao.bind();

        //A Vertex Buffer Object (VBO) is a block of memory managed by the graphics driver, and it holds the
        //vertex data itself.
        let vbo = Buffer::new().expect("Couldn't make a VBO");
        vbo.bind(BufferType::Array);
        

        //buffer the data
        buffer_data(
            BufferType::Array,
            bytemuck::cast_slice(&VERTICES),
            GL_STATIC_DRAW,
        );

        //To the graphics card the buffer is only bytes, so explain how to read attribute 0 (pos) from it.
        //This also links the attribute to the VBO that is bound right now.
        glVertexAttribPointer(
            0,                                       //attribute index, matches "location = 0" in the shader
            3,                                       //number of values per vertex: x, y, z
            GL_FLOAT,                                //type of each value (f32)
            GL_FALSE,                                //don't normalize (only matters for integer data)
            size_of::<Vertex>().try_into().unwrap(), //stride: bytes from one vertex to the next
            0 as *const _,                           //offset of the attribute within the vertex
        );

        //Attributes are off by default, so without this the shader wouldn't read from the buffer.
        glEnableVertexAttribArray(0);


        //---------- Shader program ----------

        //A program joins the shaders together into one complete pipeline. Linking also checks that they fit
        //together, such as the outputs of one matching the inputs of the next.
        let shader_program = ShaderProgram::from_vert_Frag(VERT_SHADER, FRAG_SHADER).unwrap();
        shader_program.use_program();
    }

    //---------- Main loop ----------
    //Each time around is one frame: handle events, draw, then show the result. The 'main_loop label lets us
    //break out of this loop from inside the inner one.
    'main_loop: loop {
        //Handle every event waiting in the queue (key presses, mouse movement, closing the window and so on).
        //This is needed even if we ignored them all, because otherwise the system thinks the program is frozen.
        //The second value of each event is its timestamp, which we don't need, so _ ignores it.
        while let Some(event) = sdl.poll_events() {
            match event {
                (events::Event::Quit, _) => break 'main_loop,
                _ => (),
            }
        }

        unsafe {
            //Erase the previous frame by filling the window with the clear color.
            glClear(GL_COLOR_BUFFER_BIT);

            //Draw using the active program and the bound VAO: start at vertex 0 and use 3 vertices.
            //GL_TRIANGLES means every 3 vertices make one triangle.
            glDrawArrays(GL_TRIANGLES, 0, 3);
        }
        win.swap_window();
    }
}
