use std::collections::HashSet;
use std::time::Instant;

use beryllium::*;
use glam::*;
use ogl33::*;

use super::camera::Camera;
use super::input::Key;
use super::object::*;
use super::primitives::Primitive;
use super::shader::ShaderProgram;
use super::sound::{SoundId, SoundManager};
use super::texture::Texture;
use super::text::*;
use super::clear_color;

const DEFAULT_VERT_SHADER: &str = include_str!("../shaders/vert_shader.glsl");
const DEFAULT_FRAG_SHADER: &str = include_str!("../shaders/frag_shader.glsl");
const SPLASH_FRAG_SHADER: &str = "#version 330 core
in vec3 frag_normal;

out vec4 final_color;

uniform vec4 color;
uniform mat4 view;

void main() {
    vec3 normal = normalize(frag_normal);
    if (!gl_FrontFacing) {
        normal = -normal;
    }
    vec3 v = mat3(view) * normal;

    vec3 facing = vec3(0.25, 0.4, 1.0);
    vec3 side = vec3(1.0, 0.72, 0.88);
    vec3 up = vec3(0.45, 1.0, 0.7);
    vec3 down = vec3(0.75, 0.2, 1.0);

    float side_weight = v.x * v.x;
    float facing_weight = pow(max(v.z, 0.0), 2.0) + 0.35 * pow(max(-v.z, 0.0), 2.0);
    float up_weight = pow(max(v.y, 0.0), 2.0);
    float down_weight = pow(max(-v.y, 0.0), 2.0);
    float total = max(side_weight + facing_weight + up_weight + down_weight, 0.0001);
    vec3 base = (side * side_weight + facing * facing_weight + up * up_weight + down * down_weight) / total;

    float light = 0.75 + 0.35 * max(dot(normal, normalize(vec3(0.3, 0.7, 0.8))), 0.0);
    final_color = vec4(base * light * color.rgb, 1.0);
}
";
const FPS_FONTS: &[&str] = &[
    "/System/Library/Fonts/Monaco.ttf",
    "/System/Library/Fonts/Supplemental/Andale Mono.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
];
const TEXT_FRAG_SHADER: &str = include_str!("../shaders/text_frag_shader.glsl");
pub const MAX_LIGHTS: usize = 16;
const SPLASH_FADE_IN: f32 = 0.5;
const SPLASH_HOLD: f32 = 1.5;
const SPLASH_FADE_OUT: f32 = 0.8;
const SPLASH_FRAME_TIME: f32 = 1.0 / 60.0;

struct Splash {
    logo: Object,
    text: Object,
    bar: Object,
    shader: ShaderProgram,
    white: Texture,
    text_texture: Texture,
    start: Instant,
    last_frame: Instant,
}

impl Splash {
    fn new(default_shader: ShaderId) -> Result<Self, String> {
        let mut logo = Object::new(Primitive::Mobius.into(), default_shader, TextureId(0), None, None)?;
        logo.transform.scale = Vec3::splat(2.5);

        let mut text = Object::new(Primitive::Quad.into(), default_shader, TextureId(0), None, None)?;
        text.transform.position = Vec3::new(0.0, -1.0, 0.4);
        text.transform.rotation = Quat::from_rotation_x(-0.53);
        text.transform.scale = Vec3::new(2.2, 2.2 * 121.0 / 1146.0, 1.0);

        let mut bar = Object::new(Primitive::Quad.into(), default_shader, TextureId(0), None, None)?;
        bar.transform.rotation = text.transform.rotation;

        Ok(Self {
            logo,
            text,
            bar,
            shader: ShaderProgram::from_vert_frag(DEFAULT_VERT_SHADER, SPLASH_FRAG_SHADER)?,
            white: Texture::from_png_bytes(include_bytes!("../textures/white.png"), "white.png", false)?,
            text_texture: Texture::from_png_bytes(include_bytes!("../textures/engine/logo_text.png"), "logo_text.png", false)?,
            start: Instant::now(),
            last_frame: Instant::now(),
        })
    }
}

pub struct Engine {
    pub camera: Camera,
    pub show_fps: bool,
    pub show_splash: bool,
    pub ambient_color: Vec4,
    pub fog_color: Vec3,
    pub fog_density: f32,

    objects: Vec<Object>,
    shaders: Vec<ShaderProgram>,
    textures: Vec<Texture>,
    default_shader: ShaderId,
    fonts: Vec<Font>,
    texts: Vec<Text>,
    text_shader: ShaderProgram,
    fps_text: Option<TextId>,

    keys_held: HashSet<Key>,
    keys_pressed: HashSet<Key>,
    mouse_delta: Vec2,
    mouse_clicked: bool,
    mouse_locked: bool,

    aspect: f32,
    running: bool,
    start_time: Instant,
    sound: Option<SoundManager>,
    splash: Option<Splash>,
    splash_done: bool,

    win: video::GlWindow,
    sdl: Sdl,
}

impl Engine {
    pub fn new(title: &str, width: i32, height: i32, ambient_color: Vec4) -> Result<Self, String> {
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
            show_splash: true,
            ambient_color: ambient_color,
            fog_color: Vec3::ZERO,
            fog_density: 0.0,
            objects: Vec::new(),
            shaders: Vec::new(),
            textures: Vec::new(),
            default_shader: ShaderId(0),
            fonts: Vec::new(),
            texts: Vec::new(),
            text_shader: ShaderProgram::from_vert_frag(DEFAULT_VERT_SHADER, TEXT_FRAG_SHADER)?,
            fps_text: None,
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
            splash: None,
            splash_done: false,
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
        self.shaders.push(ShaderProgram::from_vert_frag(vert_source, frag_source)?);
        Ok(ShaderId(self.shaders.len() - 1))
    }

    pub fn default_shader(&self) -> ShaderId {
        self.default_shader
    }

    pub fn load_texture(&mut self, path: &str) -> Result<TextureId, String> {
        self.loading_frame();
        self.textures.push(Texture::from_png(path)?);
        Ok(TextureId(self.textures.len() - 1))
    }

    pub fn load_sound(&mut self, path: &str) -> Result<SoundId, String> {
        self.loading_frame();
        match &mut self.sound {
            Some(sound) => sound.load_sound(path),
            None => Ok(SoundId(0)),
        }
    }

    pub fn add_sound(&mut self, bytes: &'static [u8], name: &str) -> Result<SoundId, String> {
        self.loading_frame();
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

    pub fn play_music(&mut self, id: SoundId, volume_db: f32) {
        if let Some(sound) = &mut self.sound {
            sound.play_music(id, volume_db);
        }
    }

    pub fn add_texture_rgba(&mut self, width: u32, height: u32, pixels: &[u8], pixel_art: bool) -> Result<TextureId, String> {
        self.loading_frame();
        self.textures.push(Texture::from_rgba(width, height, pixels, pixel_art)?);
        Ok(TextureId(self.textures.len() - 1))
    }

    pub fn add_texture_png(&mut self, bytes: &[u8], name: &str, pixel_art: bool) -> Result<TextureId, String> {
        self.loading_frame();
        self.textures.push(Texture::from_png_bytes(bytes, name, pixel_art)?);
        Ok(TextureId(self.textures.len() - 1))
    }

    pub fn set_background_color(&mut self, r: f32, g: f32, b: f32) {
        clear_color(r, g, b, 1.0);
    }

    pub fn add_object<'p>(&mut self, source: impl Into<MeshSource<'p>>, texture: TextureId, color: Option<Vec4>) -> Result<ObjectId, String> {
        self.loading_frame();
        self.objects.push(Object::new(source.into(), self.default_shader, texture, None, color)?);
        Ok(ObjectId(self.objects.len() - 1))
    }

    pub fn object(&mut self, id: ObjectId) -> &mut Object {
        &mut self.objects[id.0]
    }

    pub fn load_font(&mut self, path: &str, size: f32) -> Result<FontId, String> {
        let bytes = std::fs::read(super::find_asset(path)).map_err(|e| format!("Couldn't open font {path}: {e}"))?;
        self.add_font(&bytes, size)
    }

    pub fn add_font(&mut self, bytes: &[u8], size: f32) -> Result<FontId, String> {
        self.loading_frame();
        self.fonts.push(Font::from_bytes(bytes, size)?);
        Ok(FontId(self.fonts.len() - 1))
    }

    pub fn add_text(&mut self, content: &str, font: FontId) -> Result<TextId, String> {
        self.texts.push(Text::new(font, &self.fonts[font.0], content)?);
        Ok(TextId(self.texts.len() - 1))
    }

    pub fn text(&mut self, id: TextId) -> &mut Text {
        &mut self.texts[id.0]
    }

    pub fn set_text(&mut self, id: TextId, content: &str) -> Result<(), String> {
        let text = &mut self.texts[id.0];
        if text.content() == content {
            return Ok(());
        }
        let align = text.align();
        text.rebuild(&self.fonts[text.font.0], content, align)
    }

    pub fn set_text_align(&mut self, id: TextId, align: TextAlign) -> Result<(), String> {
        let text = &mut self.texts[id.0];
        let content = text.content().to_string();
        text.rebuild(&self.fonts[text.font.0], &content, align)
    }

    pub fn aspect(&self) -> f32 {
        self.aspect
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
        self.finish_splash();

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
                    self.update_fps_text(&format!("FPS: {:.0} ({:.2} ms)", fps, 1000.0 / fps));
                    fps_frames = 0;
                    fps_timer = Instant::now();
                }
            }
            if let Some(id) = self.fps_text {
                let (aspect, show) = (self.aspect, self.show_fps);
                let text = self.text(id);
                text.visible = show;
                text.transform.position = Vec3::new(-aspect + 0.04, 0.94, 0.0);
            }
        }
    }

    fn update_fps_text(&mut self, content: &str) {
        if self.fps_text.is_none() {
            let id = FPS_FONTS.iter()
                .find_map(|path| self.load_font(path, 32.0).ok())
                .and_then(|font| self.add_text("", font).ok());
            let Some(id) = id else {
                println!("{content}");
                return;
            };
            let _ = self.set_text_align(id, TextAlign::Left);
            let text = self.text(id);
            text.screen = true;
            text.transform.scale = Vec3::splat(0.06);
            text.color = Vec4::new(1.0, 1.0, 0.3, 1.0);
            self.fps_text = Some(id);
        }
        if let Some(id) = self.fps_text {
            let _ = self.set_text(id, content);
        }
    }

    fn start_splash(&mut self) -> bool {
        if !self.show_splash || self.splash_done {
            return false;
        }
        if self.splash.is_none() {
            match Splash::new(self.default_shader) {
                Ok(splash) => self.splash = Some(splash),
                Err(e) => {
                    println!("Couldn't show the splash screen: {e}");
                    self.splash_done = true;
                    return false;
                }
            }
        }
        true
    }

    fn loading_frame(&mut self) {
        if !self.running || !self.start_splash() {
            return;
        }
        let Some((since_frame, time)) = self.splash.as_ref().map(|splash| (splash.last_frame.elapsed().as_secs_f32(), splash.start.elapsed().as_secs_f32())) else { return };
        if since_frame < SPLASH_FRAME_TIME {
            return;
        }
        self.handle_events();
        self.draw_splash((time / SPLASH_FADE_IN).min(1.0), 1.0);
    }

    fn finish_splash(&mut self) {
        if !self.start_splash() {
            return;
        }
        let hold_until = self.splash.as_ref().map_or(0.0, |splash| splash.start.elapsed().as_secs_f32()).max(SPLASH_FADE_IN + SPLASH_HOLD);
        let mut fade_out_start: Option<Instant> = None;
        while self.running {
            self.handle_events();
            let Some(time) = self.splash.as_ref().map(|splash| splash.start.elapsed().as_secs_f32()) else { break };
            if fade_out_start.is_none() && (time >= hold_until || !self.keys_pressed.is_empty() || self.mouse_clicked) {
                fade_out_start = Some(Instant::now());
            }
            let fade_out = fade_out_start.map_or(1.0, |start| 1.0 - start.elapsed().as_secs_f32() / SPLASH_FADE_OUT);
            if fade_out <= 0.0 {
                break;
            }
            let fade = (time / SPLASH_FADE_IN).min(1.0).min(fade_out);
            self.draw_splash(fade, 0.0);
        }
        if let Some(splash) = self.splash.take() {
            splash.shader.delete();
        }
        self.splash_done = true;
    }

    fn draw_splash(&mut self, fade: f32, loading: f32) {
        let Some(mut splash) = self.splash.take() else { return };
        splash.last_frame = Instant::now();
        let time = splash.start.elapsed().as_secs_f32();

        let mut background = [0.0f32; 4];
        unsafe {
            glGetFloatv(GL_COLOR_CLEAR_VALUE, background.as_mut_ptr());
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }

        let view = glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 2.0, 3.4), Vec3::ZERO, Vec3::Y);
        let projection = glam::camera::rh::proj::opengl::perspective(45f32.to_radians(), self.aspect, 0.1, 100.0);

        splash.shader.use_program();
        splash.shader.set_mat4(c"view", view);
        splash.shader.set_mat4(c"projection", projection);
        splash.logo.color = Vec4::new(fade, fade, fade, 1.0);
        splash.logo.draw(&splash.shader, &splash.white);

        let text_shader = &self.text_shader;
        text_shader.use_program();
        text_shader.set_mat4(c"view", view);
        text_shader.set_mat4(c"projection", projection);
        unsafe {
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        }
        splash.text.color = Vec4::new(1.0, 1.0, 1.0, fade);
        splash.text.draw(text_shader, &splash.text_texture);

        if loading > 0.0 {
            let bar_center = Vec3::new(0.0, -1.32, 0.58);
            let right = splash.bar.transform.rotation * Vec3::X;
            splash.bar.transform.position = bar_center;
            splash.bar.transform.scale = Vec3::new(1.1, 0.012, 1.0);
            splash.bar.color = Vec4::new(1.0, 1.0, 1.0, 0.15 * fade * loading);
            splash.bar.draw(text_shader, &splash.white);
            let sweep = (time * 1.6).sin();
            splash.bar.transform.position = bar_center + right * sweep * 0.42 + Vec3::new(0.0, 0.0, 0.001);
            splash.bar.transform.scale = Vec3::new(0.26, 0.012, 1.0);
            splash.bar.color = Vec4::new(0.55, 0.7, 1.0, 0.9 * fade * loading);
            splash.bar.draw(text_shader, &splash.white);
        }

        unsafe {
            glDisable(GL_BLEND);
            glClearColor(background[0], background[1], background[2], background[3]);
        }
        self.win.swap_window();
        self.splash = Some(splash);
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
            shader.set_vec3(c"view_pos", self.camera.position);
            shader.set_vec3(c"fog_color", self.fog_color);
            shader.set_f32(c"fog_density", self.fog_density);
        }

        let lights: Vec<&Object> = self.objects.iter()
            .filter(|object| object.visible && object.light && object.light_range > 0.0)
            .take(MAX_LIGHTS)
            .collect();
        let light_positions: Vec<Vec3> = lights.iter().map(|light| light.transform.position).collect();
        let light_colors: Vec<Vec3> = lights.iter().map(|light| light.color.truncate()).collect();
        let light_ranges: Vec<f32> = lights.iter().map(|light| light.light_range.min(1.0e9)).collect();
        for shader in &self.shaders {
            shader.use_program();
            shader.set_vec3_array(c"light_positions", &light_positions);
            shader.set_vec3_array(c"light_colors", &light_colors);
            shader.set_f32_array(c"light_ranges", &light_ranges);
        }

        for object in self.objects.iter().filter(|object| object.visible) {
            let shader = &self.shaders[object.shader.0];
            shader.use_program();
            shader.set_i32(c"light_count", if object.light { 0 } else { lights.len() as i32 });
            shader.set_vec4(c"ambient_color", if object.light { Vec4::ONE } else { self.ambient_color });
            object.draw(&self.shaders[object.shader.0], &self.textures[object.texture.0]);
        }

        self.text_shader.use_program();
        self.text_shader.set_mat4(c"view", view);
        self.text_shader.set_mat4(c"projection", projection);
        unsafe {
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glDepthMask(GL_FALSE);
            glActiveTexture(GL_TEXTURE0);
        }
        for text in self.texts.iter().filter(|text| text.visible && !text.screen) {
            self.draw_text(text);
        }

        self.text_shader.set_mat4(c"view", Mat4::IDENTITY);
        self.text_shader.set_mat4(c"projection", glam::camera::rh::proj::opengl::orthographic(-self.aspect, self.aspect, -1.0, 1.0, -1.0, 1.0));
        unsafe { glDisable(GL_DEPTH_TEST); }
        for text in self.texts.iter().filter(|text| text.visible && text.screen) {
            self.draw_text(text);
        }
        unsafe {
            glEnable(GL_DEPTH_TEST);
            glDepthMask(GL_TRUE);
            glDisable(GL_BLEND);
        }
    }

    fn draw_text(&self, text: &Text) {
        self.text_shader.set_mat4(c"model", text.transform.to_mat4());
        self.text_shader.set_vec4(c"color", text.color);
        self.fonts[text.font.0].texture.bind();
        text.mesh.draw();
    }
}
