#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


use beryllium::*;
use ogl33::*;

mod engine;
use engine::*;

use std::fs;

use glam::*;

use std::time::Instant;

const WINDOW_TITLE: &str = "WRATH";

// SDL scancodes (physical key positions, so WASD works on any keyboard layout).
// beryllium exports the SDL_Scancode type but not these constants.
const SCANCODE_W: i32 = 26;
const SCANCODE_A: i32 = 4;
const SCANCODE_S: i32 = 22;
const SCANCODE_D: i32 = 7;
const SCANCODE_ESCAPE: i32 = 41;
const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;


const VERTICES: [TexturedVertex; 24] = [
    // front
    [-0.5, -0.5,  0.5,   1.0, 1.0, 1.0,   0.0, 0.0],
    [ 0.5, -0.5,  0.5,   1.0, 1.0, 1.0,   1.0, 0.0],
    [ 0.5,  0.5,  0.5,   1.0, 1.0, 1.0,   1.0, 1.0],
    [-0.5,  0.5,  0.5,   1.0, 1.0, 1.0,   0.0, 1.0],
    // back
    [ 0.5, -0.5, -0.5,   1.0, 1.0, 1.0,   0.0, 0.0],
    [-0.5, -0.5, -0.5,   1.0, 1.0, 1.0,   1.0, 0.0],
    [-0.5,  0.5, -0.5,   1.0, 1.0, 1.0,   1.0, 1.0],
    [ 0.5,  0.5, -0.5,   1.0, 1.0, 1.0,   0.0, 1.0],
    // left
    [-0.5, -0.5, -0.5,   1.0, 1.0, 1.0,   0.0, 0.0],
    [-0.5, -0.5,  0.5,   1.0, 1.0, 1.0,   1.0, 0.0],
    [-0.5,  0.5,  0.5,   1.0, 1.0, 1.0,   1.0, 1.0],
    [-0.5,  0.5, -0.5,   1.0, 1.0, 1.0,   0.0, 1.0],
    // right
    [ 0.5, -0.5,  0.5,   1.0, 1.0, 1.0,   0.0, 0.0],
    [ 0.5, -0.5, -0.5,   1.0, 1.0, 1.0,   1.0, 0.0],
    [ 0.5,  0.5, -0.5,   1.0, 1.0, 1.0,   1.0, 1.0],
    [ 0.5,  0.5,  0.5,   1.0, 1.0, 1.0,   0.0, 1.0],
    // top
    [-0.5,  0.5,  0.5,   1.0, 1.0, 1.0,   0.0, 0.0],
    [ 0.5,  0.5,  0.5,   1.0, 1.0, 1.0,   1.0, 0.0],
    [ 0.5,  0.5, -0.5,   1.0, 1.0, 1.0,   1.0, 1.0],
    [-0.5,  0.5, -0.5,   1.0, 1.0, 1.0,   0.0, 1.0],
    // bottom
    [-0.5, -0.5, -0.5,   1.0, 1.0, 1.0,   0.0, 0.0],
    [ 0.5, -0.5, -0.5,   1.0, 1.0, 1.0,   1.0, 0.0],
    [ 0.5, -0.5,  0.5,   1.0, 1.0, 1.0,   1.0, 1.0],
    [-0.5, -0.5,  0.5,   1.0, 1.0, 1.0,   0.0, 1.0],
];
// 2 triangles per face, 6 faces = 12 triangles.
const INDICES: [TriIndexes; 12] = [
    [0, 1, 2], [0, 2, 3], // front
    [4, 5, 6], [4, 6, 7], // back
    [8, 9, 10], [8, 10, 11], // left
    [12, 13, 14], [12, 14, 15], // right
    [16, 17, 18], [16, 18, 19], // top
    [20, 21, 22], [20, 22, 23], // bottom
];


fn main() {
    println!("Starting the WRATH engine");

    let sdl = Sdl::init(init::InitFlags::EVERYTHING);

    sdl.set_gl_context_major_version(3).unwrap();
    sdl.set_gl_context_minor_version(3).unwrap();
    sdl.set_gl_profile(video::GlProfile::Core).unwrap();
    sdl.set_gl_depth_bits(24).unwrap(); // ask for a depth buffer so 3D faces sort correctly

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
        resizable: true,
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
        glEnable(GL_DEPTH_TEST); // hide faces that are behind other faces
    }

    let vert_shader = fs::read_to_string("./shaders/vert_shader.glsl").expect("Failed to load shader source");
    let frag_shader = fs::read_to_string("./shaders/frag_shader.glsl").expect("Failed to load shader source");

    // Use the real pixel size (Retina screens have more pixels than the window's point size)
    let (w, h) = win.get_drawable_size();
    unsafe { glViewport(0, 0, w, h); }
    let aspect = w as f32 / h.max(1) as f32;

    let shader_program: ShaderProgram = ShaderProgram::from_vert_Frag(&vert_shader, &frag_shader).unwrap();

    shader_program.use_program();

    let texture = Texture::from_png("./textures/brick.png").unwrap();

    let mut cube = Object::new(&VERTICES, &INDICES, &shader_program, &texture, None).unwrap();

    // Starts 3 units back, same as the old fixed view matrix
    let mut camera = Camera::new(Vec3::new(0.0, 0.0, 3.0));
    
    let projection = camera::rh::proj::opengl::perspective(camera.fov.to_radians(), aspect, 0.1, 100.0);
    shader_program.set_mat4(c"projection", projection);


    let mut key_forward = false;
    let mut key_back = false;
    let mut key_left = false;
    let mut key_right = false;


    let mut mouse_locked = sdl.set_relative_mouse_mode(true).is_ok();
    if !mouse_locked {
        println!("Couldn't turn on relative mouse mode");
    }

    let start_time = Instant::now();

    // FPS tracking: count frames, print once per second
    let mut fps_frames: u32 = 0;
    let mut fps_timer = Instant::now();

    let cubes_pos = [
        Vec3::new(0.0,  0.0,  0.0),
        Vec3::new(2.0,  5.0, -15.0),
        Vec3::new(-1.5, -2.2, -2.5),
        Vec3::new(-3.8, -2.0, -12.3),
        Vec3::new(2.4, -0.4, -3.5),
        Vec3::new(-1.7,  3.0, -7.5),
        Vec3::new(1.3, -2.0, -2.5),
        Vec3::new(1.5,  2.0, -2.5),
        Vec3::new(1.5,  0.2, -1.5),
        Vec3::new(-1.3,  1.0, -1.5)
    ];

    let mut last_frame = Instant::now();
    'main_loop: loop {
        while let Some(event) = sdl.poll_events() {
            match event {
                (events::Event::Quit, _) => break 'main_loop,
                (events::Event::WindowSizeChanged { .. }, _) => {
                    let (w, h) = win.get_drawable_size();
                    unsafe { glViewport(0, 0, w, h); }

                    let aspect = w as f32 / h.max(1) as f32;
                    let projection = camera::rh::proj::opengl::perspective(
                        45f32.to_radians(), aspect, 0.1, 100.0,
                    );
                    shader_program.use_program();
                    shader_program.set_mat4(c"projection", projection);
                },
                (events::Event::Key { pressed, scancode, .. }, _) => {
                    match scancode.0 {
                        SCANCODE_W => key_forward = pressed,
                        SCANCODE_S => key_back = pressed,
                        SCANCODE_A => key_left = pressed,
                        SCANCODE_D => key_right = pressed,
                        SCANCODE_ESCAPE if pressed => {
                            let _ = sdl.set_relative_mouse_mode(false);
                            mouse_locked = false;
                        },
                        _ => (),
                    }
                },
                (events::Event::MouseButton { pressed: true, .. }, _) if !mouse_locked => {
                    mouse_locked = sdl.set_relative_mouse_mode(true).is_ok();
                },
                // Only turn the camera while the mouse is locked
                (events::Event::MouseMotion { x_delta, y_delta, .. }, _) if mouse_locked => {
                    camera.yaw += x_delta as f32 * camera.sensitivity;
                    // Screen Y goes down, pitch goes up, hence the minus
                    camera.pitch -= y_delta as f32 * camera.sensitivity;
                    // At exactly ±90 the view flips, so stop just short
                    camera.pitch = camera.pitch.clamp(-89.0, 89.0);
                    camera.update_front();
                },
                _ => (),
            }
        }

        unsafe {
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }

        let delta_time = last_frame.elapsed().as_secs_f32();
        last_frame = Instant::now();

        // WASD movement: add up the directions, then normalize so diagonals aren't faster
        let right = camera.front.cross(camera.up).normalize();
        let mut direction = Vec3::ZERO;
        if key_forward { direction += camera.front; }
        if key_back    { direction -= camera.front; }
        if key_right   { direction += right; }
        if key_left    { direction -= right; }
        camera.position += direction.normalize_or_zero() * camera.speed * delta_time;

        
        shader_program.use_program();
        shader_program.set_mat4(c"view", camera.view_matrix());

        let time_elapsed = start_time.elapsed().as_secs_f32();

        let axis: Vec3 = Vec3::new(0.5, 1.0, 0.0).normalize();
        for pos in cubes_pos {
            cube.transform.position = pos;
            cube.transform.rotation = Quat::from_axis_angle(axis, time_elapsed * 50f32.to_radians());
            cube.draw();
        }

        

        win.swap_window();

        fps_frames += 1;
        let fps_elapsed = fps_timer.elapsed().as_secs_f32();
        if fps_elapsed >= 1.0 {
            let fps = fps_frames as f32 / fps_elapsed;
            println!("FPS: {:.1} ({:.2} ms/frame)", fps, 1000.0 / fps);
            fps_frames = 0;
            fps_timer = Instant::now();
        }
    }
}

