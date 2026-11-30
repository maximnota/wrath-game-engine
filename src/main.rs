//In release builds on Windows, use the "windows" subsystem instead of "console", so that no terminal window
//opens next to the game. Debug builds keep the console so println! output is visible. Ignored on other systems.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//beryllium wraps SDL2, which handles the things each operating system does differently: windows, input and
//creating an OpenGL context.
use beryllium::*;
//ogl33 gives us the raw OpenGL 3.3 functions and constants, which are how we talk to the graphics card.
use ogl33::{
    GL_ARRAY_BUFFER, GL_COLOR_BUFFER_BIT, GL_COMPILE_STATUS, GL_FALSE, GL_FLOAT, GL_FRAGMENT_SHADER,
    GL_LINK_STATUS, GL_STATIC_DRAW, GL_TRIANGLES, GL_VERTEX_SHADER, glAttachShader, glBindBuffer,
    glBindVertexArray, glBufferData, glClear, glClearColor, glCompileShader, glCreateProgram,
    glCreateShader, glDeleteShader, glDrawArrays, glEnableVertexAttribArray, glGenBuffers,
    glGenVertexArrays, glGetProgramInfoLog, glGetProgramiv, glGetShaderInfoLog, glGetShaderiv,
    glLinkProgram, glShaderSource, glUseProgram, glVertexAttribPointer, load_gl_with,
};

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
        //Use the full resolution of high-DPI screens (such as Retina). The area we draw to can then have more
        //pixels than the window size above, for example 1600x1200.
        allow_high_dpi: true,
        borderless: false,
        resizable: true,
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
        glClearColor(0.2, 0.3, 0.3, 1.0);

        //---------- Send the triangle to the graphics card ----------
        //OpenGL works as a state machine: you "bind" an object to make it the current one, and the functions
        //that follow act on whatever is currently bound.

        //A Vertex Array Object (VAO) remembers how vertex data is laid out and which buffers it comes from.
        //glGenVertexArrays writes the new object's id into vao. Ids are never 0, so 0 means it failed.
        let mut vao = 0;
        glGenVertexArrays(1, &mut vao);
        assert_ne!(vao, 0);

        //Bind the VAO first, so that it records the attribute setup below. The Core profile requires a VAO to
        //be bound. VAOs aren't buffers, so they have their own bind function instead of glBindBuffer.
        glBindVertexArray(vao);

        //A Vertex Buffer Object (VBO) is a block of memory managed by the graphics driver, and it holds the
        //vertex data itself.
        let mut vbo = 0;
        glGenBuffers(1, &mut vbo);
        assert_ne!(vbo, 0);

        //GL_ARRAY_BUFFER is the binding point used for vertex data.
        glBindBuffer(GL_ARRAY_BUFFER, vbo);

        //Copy the vertices into the bound VBO.
        glBufferData(
            GL_ARRAY_BUFFER,
            size_of_val(&VERTICES) as isize, //size in BYTES, not the number of vertices
            VERTICES.as_ptr().cast(),        //where to copy from
            GL_STATIC_DRAW,                  //a hint that the data is set once and drawn many times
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

        //---------- Vertex shader ----------

        //Create an empty shader object. Like before, 0 means it failed.
        let vertex_shader = glCreateShader(GL_VERTEX_SHADER);
        assert_ne!(vertex_shader, 0);

        //Give the shader its source code. OpenGL expects an array of strings and an array of their lengths, so
        //we pass pointers to one of each. Rust strings don't end with a zero byte like C strings do, which is
        //why the length is needed.
        glShaderSource(
            vertex_shader,
            1, //number of strings
            &(VERT_SHADER.as_bytes().as_ptr().cast()),
            &(VERT_SHADER.len().try_into().unwrap()),
        );

        glCompileShader(vertex_shader);

        //Compiling doesn't return an error, so we have to ask whether it worked. The answer is written into
        //success, and 0 means it failed.
        let mut success: i32 = 0;
        glGetShaderiv(vertex_shader, GL_COMPILE_STATUS, &mut success);

        if success == 0 {
            //Get the error message. OpenGL writes up to 1024 bytes into the Vec's reserved memory, and writes
            //how many it used into log_len.
            let mut v: Vec<u8> = Vec::with_capacity(1024);
            let mut log_len = 0_i32;

            glGetShaderInfoLog(vertex_shader, 1024, &mut log_len, v.as_mut_ptr().cast());

            //The Vec doesn't know that OpenGL wrote into it, so tell it how many bytes are now valid.
            v.set_len(log_len.try_into().unwrap());
            panic!("Vertex Compile Error: {}", String::from_utf8_lossy(&v));
        }

        //---------- Fragment shader ----------
        //Same steps as the vertex shader: create, give it source, compile, check.

        let fragment_shader = glCreateShader(GL_FRAGMENT_SHADER);
        assert_ne!(fragment_shader, 0);

        glShaderSource(
            fragment_shader,
            1,
            &(FRAG_SHADER.as_bytes().as_ptr().cast()),
            &(FRAG_SHADER.len().try_into().unwrap()),
        );

        glCompileShader(fragment_shader);

        let mut success = 0;
        glGetShaderiv(fragment_shader, GL_COMPILE_STATUS, &mut success);

        if success == 0 {
            let mut v: Vec<u8> = Vec::with_capacity(1024);
            let mut log_len = 0_i32;

            glGetShaderInfoLog(fragment_shader, 1024, &mut log_len, v.as_mut_ptr().cast());

            v.set_len(log_len.try_into().unwrap());
            panic!("Fragment Compile Error: {}", String::from_utf8_lossy(&v));
        }

        //---------- Shader program ----------

        //A program joins the shaders together into one complete pipeline. Linking also checks that they fit
        //together, such as the outputs of one matching the inputs of the next.
        let shader_program = glCreateProgram();
        assert_ne!(shader_program, 0);

        glAttachShader(shader_program, vertex_shader);
        glAttachShader(shader_program, fragment_shader);
        glLinkProgram(shader_program);

        //Check for link errors. Programs have their own versions of these functions.
        let mut success = 0;
        glGetProgramiv(shader_program, GL_LINK_STATUS, &mut success);

        if success == 0 {
            let mut v: Vec<u8> = Vec::with_capacity(1024);
            let mut log_len = 0_i32;

            glGetProgramInfoLog(shader_program, 1024, &mut log_len, v.as_mut_ptr().cast());

            v.set_len(log_len.try_into().unwrap());
            panic!("Program Link Error: {}", String::from_utf8_lossy(&v));
        }

        //The linked program has its own compiled code, so we are done with the separate shaders.
        //This only marks them for deletion: they are freed once they aren't attached to any program, so when
        //they are detached or the program is deleted.
        glDeleteShader(vertex_shader);
        glDeleteShader(fragment_shader);

        //Make this the program used for drawing. Linking it isn't enough. Like a bound object, it stays active
        //until it is changed, so with only one program we don't have to set it again every frame.
        glUseProgram(shader_program);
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

        //There are two buffers: we draw to the hidden back buffer while the front buffer is on screen. Swapping
        //them shows the finished frame, so a half-drawn one is never visible.
        win.swap_window();
    }

    //Leaving the loop ends main. Rust drops variables in reverse order, so win is destroyed first (closing the
    //window and deleting the OpenGL context), and then sdl shuts SDL down.
}
