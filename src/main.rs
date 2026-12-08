use macroquad::prelude::*;

const MOVEMENT_SPEED: f32 = 200.0;
const BOOST_SPEED: f32 = 2.0;

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}

#[macroquad::main("My game")]
async fn main() {
    rand::srand(miniquad::date::now() as u64);
    let mut squares: Vec<Shape> = vec![];
    let mut squares_bg: Vec<Shape> = vec![];
    let mut circle = Shape {
        size: 16.0,
        speed: MOVEMENT_SPEED,
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
    };

    loop {
        let delta_time = get_frame_time();
        clear_background(DARKPURPLE);

        let speed = MOVEMENT_SPEED * delta_time;
        let speed = if is_key_down(KeyCode::LeftShift) {
            speed * BOOST_SPEED
        } else {
            speed
        };

        if is_key_down(KeyCode::Right) {
            circle.x += speed;
        }
        if is_key_down(KeyCode::Left) {
            circle.x -= speed;
        }
        if is_key_down(KeyCode::Down) {
            circle.y += speed;
        }
        if is_key_down(KeyCode::Up) {
            circle.y -= speed;
        }

        circle.x = clamp(circle.x, circle.size, screen_width() - circle.size);
        circle.y = clamp(circle.y, circle.size, screen_height() - circle.size);

        //Generate squares bg
        if rand::gen_range(0, 99) >= 90 {
            let size = rand::gen_range(32.0, 64.0);
            squares_bg.push(Shape {
                size,
                speed: rand::gen_range(90.0, 180.0),
                x: rand::gen_range(size / 2.0, screen_width()),
                y: -size,
            })
        }
        //Generate squares
        if rand::gen_range(0, 99) >= 95 {
            let size = rand::gen_range(16.0, 64.0);
            squares.push(Shape {
                size,
                speed: rand::gen_range(50.0, 150.0),
                x: rand::gen_range(size / 2.0, screen_width() - size / 2.0),
                y: -size,
            })
        }

        //Move squares bg
        for square in &mut squares_bg {
            square.y += square.speed * delta_time;
        }

        //Move squares
        for square in &mut squares {
            square.y += square.speed * delta_time;
        }

        //Remove squares
        squares.retain(|square| square.y < screen_height() + square.size);

        //Remove squares bg
        squares_bg.retain(|square| square.y < screen_height() + square.size);

        //Draw everything
        for square in &squares_bg {
            draw_rectangle(
                square.x,
                square.y,
                square.size,
                square.size,
                Color {
                    r: 0.0,
                    g: 0.89,
                    b: 0.11,
                    a: 0.1,
                },
            );
        }
        draw_circle(circle.x, circle.y, circle.size, YELLOW);
        for square in &squares {
            draw_rectangle(square.x, square.y, square.size, square.size, GREEN);
        }

        next_frame().await
    }
}
