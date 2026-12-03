use std::collections::HashSet;
use std::time::Instant;

use beryllium::*;
use glam::*;
use ogl33::*;

use super::camera::Camera;
use super::input::Key;
use super::object::*;
use super::shader::ShaderProgram;
use super::sound::{SoundId, SoundManager};
use super::texture::Texture;
use super::clear_color;

const DEFAULT_VERT_SHADER: &str = include_str!("../shaders/vert_shader.glsl");
const DEFAULT_FRAG_SHADER: &str = include_str!("../shaders/frag_shader.glsl");

pub struct Engine {
    pub camera: Camera,
    pub show_fps: bool,

    objects: Vec<Object>,
    shaders: Vec<ShaderProgram>,
    textures: Vec<Texture>,
    default_shader: ShaderId,

    keys_held: HashSet<Key>,
    keys_pressed: HashSet<Key>,
    mouse_delta: Vec2,
    mouse_clicked: bool,
    mouse_locked: bool,

    aspect: f32,
    running: bool,
    start_time: Instant,
    sound: Option<SoundManager>,

    win: video::GlWindow,
    sdl: Sdl,
}

impl Engine {
    pub fn new(title: &str, width: i32, height: i32) -> Result<Self, String> {
        let sdl = Sdl::init(init::InitFlags::EVERYTHING);

        sdl.set_gl_context_major_version(3).map_err(|e| format!("{e:?}"))?;
        sdl.set_gl_context_minor_version(3).map_err(|e| format!("{e:?}"))?;
        sdl.set_gl_profile(video::GlProfile::Core).map_err(|e| format!("{e:?}"))?;
        sdl.set_gl_depth_bits(24).map_err(|e| format!("{e:?}"))?;

        #[cfg(target_os = "macos")]
        {
            sdl.set_gl_context_flags(video::GlContextFlags::FORWARD_COMPATIBLE).map_err(|e| format!("{e:?}"))?;
        }

        let win = sdl
            .create_gl_window(video::CreateWinArgs {
                title,
                width,
                height,
                allow_high_dpi: true,
                borderless: false,
                resizable: true,
            })
            .map_err(|e| format!("Couldn't make a window and context: {e:?}"))?;

        if let Err(e) = win.set_swap_interval(video::GlSwapInterval::Vsync) {
            println!("Couldn't turn on vsync: {e:?}");
        }

        unsafe {
            load_gl_with(|f_name| win.get_proc_address(f_name.cast()));
            glEnable(GL_DEPTH_TEST);
        }
        clear_color(0.2, 0.3, 0.3, 1.0);

        let mut engine = Self {
            camera: Camera::new(Vec3::new(0.0, 0.0, 3.0)),
            show_fps: true,
            objects: Vec::new(),
            shaders: Vec::new(),
            textures: Vec::new(),
            default_shader: ShaderId(0),
            keys_held: HashSet::new(),
            keys_pressed: HashSet::new(),
            mouse_delta: Vec2::ZERO,
            mouse_clicked: false,
            mouse_locked: false,
            aspect: 1.0,
            running: true,
            start_time: Instant::now(),
            sound: match SoundManager::new() {
                Ok(sound) => Some(sound),
                Err(e) => {
                    println!("{e}, sound is turned off");
                    None
                }
            },
            win,
            sdl,
        };
        engine.default_shader = engine.add_shader(DEFAULT_VERT_SHADER, DEFAULT_FRAG_SHADER)?;
        engine.update_viewport();
        Ok(engine)
    }

    pub fn load_shader(&mut self, vert_path: &str, frag_path: &str) -> Result<ShaderId, String> {
        let vert = std::fs::read_to_string(vert_path)
            .map_err(|e| format!("Couldn't read shader {vert_path}: {e}"))?;
        let frag = std::fs::read_to_string(frag_path)
            .map_err(|e| format!("Couldn't read shader {frag_path}: {e}"))?;
        self.add_shader(&vert, &frag)
    }

    pub fn add_shader(&mut self, vert_source: &str, frag_source: &str) -> Result<ShaderId, String> {
        self.shaders.push(ShaderProgram::from_vert_Frag(vert_source, frag_source)?);
        Ok(ShaderId(self.shaders.len() - 1))
    }

    pub fn default_shader(&self) -> ShaderId {
        self.default_shader
    }

    pub fn load_texture(&mut self, path: &str) -> Result<TextureId, String> {
        self.textures.push(Texture::from_png(path)?);
        Ok(TextureId(self.textures.len() - 1))
    }

    pub fn load_sound(&mut self, path: &str) -> Result<SoundId, String> {
        match &mut self.sound {
            Some(sound) => sound.load_sound(path),
            None => Ok(SoundId(0)),
        }
    }

    pub fn add_sound(&mut self, bytes: &'static [u8], name: &str) -> Result<SoundId, String> {
        match &mut self.sound {
            Some(sound) => sound.add_sound(bytes, name),
            None => Ok(SoundId(0)),
        }
    }

    pub fn play_sound(&mut self, id: SoundId) {
        if let Some(sound) = &mut self.sound {
            sound.play_sound(id);
        }
    }

    pub fn add_texture_png(&mut self, bytes: &[u8], name: &str, pixel_art: bool) -> Result<TextureId, String> {
        self.textures.push(Texture::from_png_bytes(bytes, name, pixel_art)?);
        Ok(TextureId(self.textures.len() - 1))
    }

    pub fn set_background_color(&mut self, r: f32, g: f32, b: f32) {
        clear_color(r, g, b, 1.0);
    }

    pub fn add_object<'p>(&mut self, source: impl Into<MeshSource<'p>>, texture: TextureId) -> Result<ObjectId, String> {
        self.objects.push(Object::new(source.into(), self.default_shader, texture, None)?);
        Ok(ObjectId(self.objects.len() - 1))
    }

    pub fn object(&mut self, id: ObjectId) -> &mut Object {
        &mut self.objects[id.0]
    }

    pub fn time(&self) -> f32 {
        self.start_time.elapsed().as_secs_f32()
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn key_held(&self, key: Key) -> bool {
        self.keys_held.contains(&key)
    }

    pub fn key_pressed(&self, key: Key) -> bool {
        self.keys_pressed.contains(&key)
    }

    pub fn mouse_delta(&self) -> Vec2 {
        self.mouse_delta
    }

    pub fn mouse_clicked(&self) -> bool {
        self.mouse_clicked
    }

    pub fn mouse_locked(&self) -> bool {
        self.mouse_locked
    }

    pub fn set_mouse_locked(&mut self, locked: bool) {
        self.mouse_locked = self.sdl.set_relative_mouse_mode(locked).is_ok() && locked;
    }

    pub fn run(&mut self, mut update: impl FnMut(&mut Engine, f32)) {
        let mut last_frame = Instant::now();
        let mut fps_frames: u32 = 0;
        let mut fps_timer = Instant::now();

        while self.running {
            self.handle_events();

            let dt = last_frame.elapsed().as_secs_f32();
            last_frame = Instant::now();

            update(self, dt);

            self.draw();
            self.win.swap_window();

            if self.show_fps {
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
    }

    fn handle_events(&mut self) {
        self.keys_pressed.clear();
        self.mouse_delta = Vec2::ZERO;
        self.mouse_clicked = false;

        while let Some((event, _)) = self.sdl.poll_events() {
            match event {
                events::Event::Quit => self.running = false,
                events::Event::WindowSizeChanged { .. } => self.update_viewport(),
                events::Event::Key { pressed, repeat, scancode, .. } => {
                    let key = Key(scancode.0);
                    if pressed {
                        if repeat == 0 {
                            self.keys_pressed.insert(key);
                        }
                        self.keys_held.insert(key);
                    } else {
                        self.keys_held.remove(&key);
                    }
                }
                events::Event::MouseButton { pressed: true, .. } => self.mouse_clicked = true,
                events::Event::MouseMotion { x_delta, y_delta, .. } => {
                    self.mouse_delta += Vec2::new(x_delta as f32, y_delta as f32);
                }
                _ => (),
            }
        }
    }

    fn update_viewport(&mut self) {
        let (w, h) = self.win.get_drawable_size();
        unsafe { glViewport(0, 0, w, h); }
        self.aspect = w as f32 / h.max(1) as f32;
    }

    fn draw(&self) {
        unsafe { glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT); }

        let view = self.camera.view_matrix();
        let projection = self.camera.projection_matrix(self.aspect);
        for shader in &self.shaders {
            shader.use_program();
            shader.set_mat4(c"view", view);
            shader.set_mat4(c"projection", projection);
        }

        for object in self.objects.iter().filter(|object| object.visible) {
            object.draw(&self.shaders[object.shader.0], &self.textures[object.texture.0]);
        }
    }
}
