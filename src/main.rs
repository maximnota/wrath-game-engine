#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


use beryllium::*;
//ogl33 gives us the raw OpenGL 3.3 functions and constants, which are how we talk to the graphics card.
use ogl33::*;

mod helper_funcs;
use helper_funcs::*;

use std::fs;

const WINDOW_TITLE: &str = "WRATH";
const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;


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
    }

    let vert_shader = fs::read_to_string("./shaders/vert_shader.glsl").expect("Failed to load shader source");
    let frag_shader = fs::read_to_string("./shaders/frag_shader.glsl").expect("Failed to load shader source");

    let shader_program = ShaderProgram::from_vert_Frag(&vert_shader, &frag_shader).unwrap();

    let texture = Texture::from_png("./textures/brick.png").unwrap();

    let square = Object::new(&VERTICES, &INDICES, &shader_program, &texture).unwrap();

    'main_loop: loop {
        while let Some(event) = sdl.poll_events() {
            match event {
                (events::Event::Quit, _) => break 'main_loop,
                _ => (),
            }
        }

        unsafe {
            glClear(GL_COLOR_BUFFER_BIT);
        }
        square.draw();
        win.swap_window();
    }
}
