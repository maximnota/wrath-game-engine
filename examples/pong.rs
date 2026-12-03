use glam::*;
use wrath_game_engine::*;

const FIELD_HALF_WIDTH: f32 = 5.0;
const FIELD_HALF_HEIGHT: f32 = 3.5;
const PADDLE_X: f32 = 4.5;
const PADDLE_SIZE: Vec3 = Vec3::new(0.25, 1.5, 1.0);
const PADDLE_SPEED: f32 = 6.0;
const BALL_SIZE: f32 = 0.3;
const BALL_START_SPEED: f32 = 5.0;
const BALL_SPEEDUP: f32 = 1.05;
const MAX_BOUNCE_ANGLE: f32 = 60.0;
const AI_SPEED: f32 = 4.5;
const AI_REACTION_X: f32 = -1.0;
const AI_DEAD_ZONE: f32 = 0.15;

fn main() -> Result<(), String> {
    let mut engine = Engine::new("Pong", 800, 600)?;
    engine.show_fps = false;
    engine.camera.position = Vec3::new(0.0, 0.0, 10.0);
    engine.camera.orthographic = Some(FIELD_HALF_HEIGHT * 2.0 + 1.0);

    let white = engine.add_texture_png(include_bytes!("../textures/white.png"), "white.png")?;

    let left = engine.add_object(Primitive::Quad, white)?;
    let right = engine.add_object(Primitive::Quad, white)?;
    for (id, x) in [(left, -PADDLE_X), (right, PADDLE_X)] {
        let paddle = engine.object(id);
        paddle.transform.scale = PADDLE_SIZE;
        paddle.transform.position = Vec3::new(x, 0.0, 0.0);
    }

    let ball = engine.add_object(Primitive::Circle, white)?;
    engine.object(ball).transform.scale = Vec3::new(BALL_SIZE, BALL_SIZE, 1.0);

    for y in [FIELD_HALF_HEIGHT + 0.1, -FIELD_HALF_HEIGHT - 0.1] {
        let wall = engine.add_object(Primitive::Quad, white)?;
        let wall = engine.object(wall);
        wall.transform.scale = Vec3::new(FIELD_HALF_WIDTH * 2.0 + 1.0, 0.1, 1.0);
        wall.transform.position = Vec3::new(0.0, y, 0.0);
    }

    for i in 0..9 {
        let dash = engine.add_object(Primitive::Quad, white)?;
        let dash = engine.object(dash);
        dash.transform.scale = Vec3::new(0.05, 0.4, 1.0);
        dash.transform.position = Vec3::new(0.0, (i as f32 - 4.0) * 0.8, -0.5);
    }

    println!("Pong: you are the left paddle. W/S or Up/Down to move, Esc quits");

    let ball_radius = BALL_SIZE / 2.0;
    let mut ball_pos = Vec2::ZERO;
    let mut ball_vel = Vec2::new(1.0, 0.5).normalize() * BALL_START_SPEED;
    let mut score_left = 0u32;
    let mut score_right = 0u32;
    let mut ai_aim = 0.0;

    engine.run(move |engine, dt| {
        if engine.key_pressed(Key::ESCAPE) {
            engine.quit();
        }

        let paddle_limit = FIELD_HALF_HEIGHT - PADDLE_SIZE.y / 2.0;

        let mut direction = 0.0;
        if engine.key_held(Key::W) || engine.key_held(Key::UP) { direction += 1.0; }
        if engine.key_held(Key::S) || engine.key_held(Key::DOWN) { direction -= 1.0; }
        let player = &mut engine.object(left).transform.position;
        player.y = (player.y + direction * PADDLE_SPEED * dt).clamp(-paddle_limit, paddle_limit);

        let ai = &mut engine.object(right).transform.position;
        let target = if ball_vel.x > 0.0 && ball_pos.x > AI_REACTION_X {
            ball_pos.y + ai_aim
        } else {
            0.0
        };
        let gap = target - ai.y;
        if gap.abs() > AI_DEAD_ZONE {
            ai.y += gap.signum() * (AI_SPEED * dt).min(gap.abs());
        }
        ai.y = ai.y.clamp(-paddle_limit, paddle_limit);

        ball_pos += ball_vel * dt;

        let wall_limit = FIELD_HALF_HEIGHT - ball_radius;
        if ball_pos.y.abs() > wall_limit {
            ball_pos.y = ball_pos.y.clamp(-wall_limit, wall_limit);
            ball_vel.y = -ball_vel.y;
        }

        for (id, side) in [(left, -1.0), (right, 1.0)] {
            let paddle = engine.object(id).transform.position;
            let moving_toward = ball_vel.x * side > 0.0;
            let reach_x = PADDLE_SIZE.x / 2.0 + ball_radius;
            let reach_y = PADDLE_SIZE.y / 2.0 + ball_radius;
            if moving_toward
                && (ball_pos.x - paddle.x).abs() < reach_x
                && (ball_pos.y - paddle.y).abs() < reach_y
            {
                let offset = ((ball_pos.y - paddle.y) / reach_y).clamp(-1.0, 1.0);
                let angle = (offset * MAX_BOUNCE_ANGLE).to_radians();
                let speed = ball_vel.length() * BALL_SPEEDUP;
                ball_vel = Vec2::new(-side * angle.cos(), angle.sin()) * speed;
                ball_pos.x = paddle.x - side * reach_x;
                if side < 0.0 {
                    ai_aim = (engine.time() * 7.3).sin() * PADDLE_SIZE.y * 0.4;
                }
            }
        }

        if ball_pos.x.abs() > FIELD_HALF_WIDTH + 1.0 {
            let left_scored = ball_pos.x > 0.0;
            if left_scored { score_left += 1; } else { score_right += 1; }
            println!("You {score_left} - {score_right} AI");

            let serve_toward = if left_scored { 1.0 } else { -1.0 };
            let serve_y = if (score_left + score_right) % 2 == 0 { 0.5 } else { -0.5 };
            ball_pos = Vec2::ZERO;
            ball_vel = Vec2::new(serve_toward, serve_y).normalize() * BALL_START_SPEED;
        }

        engine.object(ball).transform.position = ball_pos.extend(0.0);
    });

    Ok(())
}
