use glam::*;
use wrath_game_engine::*;

const CORAL: Vec4 = Vec4::new(1.0, 0.5, 0.31, 1.0);

fn main() -> Result<(), String> {
    let mut engine = Engine::new("WRATH - Lighting", 800, 600, Vec4::new(0.1, 0.1, 0.1, 1.0))?;
    engine.set_background_color(0.1, 0.1, 0.1);
    engine.set_mouse_locked(true);
    engine.camera.position = Vec3::new(0.5, 0.5, 5.0);

    let white = engine.add_texture_png(include_bytes!("../textures/white.png"), "white.png", false)?;

    engine.add_object(Primitive::Cube, white, Some(CORAL))?;

    let lamp = engine.add_object(Primitive::Cube, white, None)?;
    let lamp_object = engine.object(lamp);
    lamp_object.transform.position = Vec3::new(1.2, 1.0, 2.0);
    lamp_object.transform.scale = Vec3::splat(0.2);
    lamp_object.light = true;

    println!("Mouse + WASD to look around, 1-5 to change the light colour, Esc unlocks the mouse");

    engine.run(|engine, dt| {
        camera_controls(engine, dt);

        let colors = [
            (Key::NUM_1, Vec4::new(1.0, 1.0, 1.0, 1.0)),
            (Key::NUM_2, Vec4::new(1.0, 0.0, 0.0, 1.0)),
            (Key::NUM_3, Vec4::new(0.0, 1.0, 0.0, 1.0)),
            (Key::NUM_4, Vec4::new(0.0, 0.0, 1.0, 1.0)),
            (Key::NUM_5, Vec4::new(1.0, 0.8, 0.5, 1.0)),
        ];
        for (key, color) in colors {
            if engine.key_pressed(key) {
                engine.object(lamp).color = color;
            }
        }
    });

    Ok(())
}

fn camera_controls(engine: &mut Engine, dt: f32) {
    if engine.key_pressed(Key::ESCAPE) {
        engine.set_mouse_locked(false);
    }
    if engine.mouse_clicked() && !engine.mouse_locked() {
        engine.set_mouse_locked(true);
    }

    if engine.mouse_locked() {
        let mouse = engine.mouse_delta();
        let camera = &mut engine.camera;
        camera.yaw += mouse.x * camera.sensitivity;
        camera.pitch -= mouse.y * camera.sensitivity;
        camera.pitch = camera.pitch.clamp(-89.0, 89.0);
        camera.update_front();
    }

    let front = engine.camera.front;
    let right = front.cross(engine.camera.up).normalize();
    let mut direction = Vec3::ZERO;
    if engine.key_held(Key::W) { direction += front; }
    if engine.key_held(Key::S) { direction -= front; }
    if engine.key_held(Key::D) { direction += right; }
    if engine.key_held(Key::A) { direction -= right; }

    let camera = &mut engine.camera;
    camera.position += direction.normalize_or_zero() * camera.speed * dt;
}
