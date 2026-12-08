use macroquad::prelude::*;

const MOVEMENT_SPEED: f32 = 200.0;
const BOOST_SPEED: f32 = 2.0;

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}

impl Shape {
    fn collides_with(&self, other: &Self, with_circle: bool) -> bool {
        if with_circle {
            self.circle().overlaps_rect(&other.rect())
        } else {
            self.rect().overlaps(&other.rect())
        }
    }

    fn rect(&self) -> Rect {
        Rect {
            x: self.x - self.size / 2.0,
            y: self.y - self.size / 2.0,
            w: self.size,
            h: self.size,
        }
    }

    fn circle(&self) -> Circle {
        Circle {
            x: self.x - self.size / 2.0,
            y: self.y - self.size / 2.0,
            r: self.size / 2.0,
        }
    }
}

#[macroquad::main("My game")]
async fn main() {
    let mut gameover: bool = false;

    rand::srand(miniquad::date::now() as u64);
    let mut squares: Vec<Shape> = vec![];
    let mut squares_bg: Vec<Shape> = vec![];
    let mut circle = Shape {
        size: 32.0,
        speed: MOVEMENT_SPEED,
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
    };

    loop {
        if !gameover {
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

            circle.x = clamp(
                circle.x,
                circle.size / 2.0,
                screen_width() - (circle.size / 2.0),
            );
            circle.y = clamp(
                circle.y,
                circle.size / 2.0,
                screen_height() - (circle.size / 2.0),
            );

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
            draw_circle(circle.x, circle.y, circle.size / 2.0, YELLOW);
            for square in &squares {
                draw_rectangle(square.x, square.y, square.size, square.size, GREEN);
            }
            if squares
                .iter()
                .any(|square| circle.collides_with(square, true))
            {
                gameover = true;
            }
        }

        if gameover {
            let text = "GAME OVER!";
            let text_dimensions = measure_text(text, None, 50, 1.0);
            draw_text(
                text,
                screen_width() / 2.0 - text_dimensions.width / 2.0,
                (screen_height() / 2.0) + text_dimensions.offset_y - text_dimensions.height,
                50.0,
                RED,
            );
        }

        if gameover && is_key_pressed(KeyCode::Space) {
            squares.clear();
            squares_bg.clear();
            circle.x = screen_width() / 2.0;
            circle.y = screen_height() / 2.0;
            gameover = false;
        }

        next_frame().await
    }
}
