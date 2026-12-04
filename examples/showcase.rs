#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use wrath_game_engine::*;

use glam::*;

fn main() -> Result<(), String> {
    println!("Starting the WRATH engine");

    let mut engine = Engine::new("WRATH", 800, 600, Vec4::ONE)?;
    engine.set_mouse_locked(true);

    let brick = engine.load_texture("./textures/brick.png")?;

    let shapes: Vec<MeshSource> = vec![
        Primitive::Cube.into(),
        Primitive::Plane.into(),
        Primitive::Sphere.into(),
        Primitive::Pyramid.into(),
        Primitive::Circle.into(),
        Primitive::Triangle.into(),
        "./models/pyramid.obj".into(),
    ];


    let count = shapes.len() as f32;
    let mut showcase = Vec::new();

    for (i, shape) in shapes.into_iter().enumerate() {
        let id = engine.add_object(shape, brick, None)?;
        engine.object(id).transform.position = Vec3::new((i as f32 - (count - 1.0) / 2.0) * 1.2, -1.5, 0.0);
        showcase.push(id);
    }

    engine.run(|engine, dt| {
        camera_controls(engine, dt);

        let angle = engine.time() * 0.5;
        for &id in &showcase {
            engine.object(id).transform.rotation = Quat::from_rotation_y(angle);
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
