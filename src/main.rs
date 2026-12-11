use macroquad::prelude::*;

const MOVEMENT_SPEED: f32 = 200.0;
const BOOST_SPEED: f32 = 2.0;
const BULLET_SPEED: f32 = 400.0;

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
    collided: bool,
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
            x: self.x,
            y: self.y,
            w: self.size,
            h: self.size,
        }
    }

    fn circle(&self) -> Circle {
        Circle {
            x: self.x,
            y: self.y,
            r: self.size / 2.0,
        }
    }
}

#[macroquad::main("My game")]
async fn main() {
    let mut gameover: bool = false;

    let reload_time: f64 = 0.5;
    let mut can_shoot: bool = true;
    let mut current_time = get_time();

    rand::srand(miniquad::date::now() as u64);
    let mut squares: Vec<Shape> = vec![];
    let mut bullets: Vec<Shape> = vec![];
    let mut squares_bg: Vec<Shape> = vec![];
    let mut circle = Shape {
        size: 32.0,
        speed: MOVEMENT_SPEED,
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
        collided: false,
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

            //check if can shoot
            if get_time() - current_time >= reload_time && can_shoot == false {
                can_shoot = true;
            }

            //Bullet shooting
            if can_shoot {
                if is_key_down(KeyCode::Space) {
                    bullets.push(Shape {
                        x: circle.x,
                        y: circle.y,
                        speed: circle.speed * 2.0,
                        size: 5.0,
                        collided: false,
                    });
                    //reset reload
                    can_shoot = false;
                    current_time = get_time();
                }
            }

            for bullet in &mut bullets {
                bullet.y -= bullet.speed * delta_time;
            }

            bullets.retain(|bullet| bullet.y > 0.0 - bullet.size / 2.0);

            //Check if the square has been shot
            for square in squares.iter_mut() {
                for bullet in bullets.iter_mut() {
                    if bullet.collides_with(square, true) {
                        bullet.collided = true;
                        square.collided = true;
                    }
                }
            }

            //Delete shooted squares and bullets
            bullets.retain(|bullet| !bullet.collided);
            squares.retain(|square| !square.collided);

            //Generate squares bg
            if rand::gen_range(0, 99) >= 90 {
                let size = rand::gen_range(32.0, 64.0);
                squares_bg.push(Shape {
                    size,
                    speed: rand::gen_range(90.0, 180.0),
                    x: rand::gen_range(size / 2.0, screen_width()),
                    y: -size,
                    collided: false,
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
                    collided: false,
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

            for bullet in &bullets {
                draw_circle(bullet.x, bullet.y, bullet.size / 2.0, RED);
            }
            //bullet collider
            // for bullet in &bullets {
            //     draw_circle_lines(
            //         bullet.circle().x,
            //         bullet.circle().y,
            //         bullet.circle().r,
            //         1.0,
            //         BLUE,
            //     );
            // }

            draw_circle(circle.x, circle.y, circle.size / 2.0, YELLOW);
            //circle collider
            // draw_circle_lines(
            //     circle.circle().x,
            //     circle.circle().y,
            //     circle.circle().r,
            //     3.0,
            //     BLUE,
            // );
            for square in &squares {
                draw_rectangle(square.x, square.y, square.size, square.size, GREEN);
            }
            //squares collider
            // for square in &squares {
            //     draw_rectangle_lines(
            //         square.rect().x,
            //         square.rect().y,
            //         square.rect().w,
            //         square.rect().h,
            //         3.0,
            //         BLUE,
            //     );
            // }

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
            bullets.clear();
            circle.x = screen_width() / 2.0;
            circle.y = screen_height() / 2.0;
            gameover = false;
        }

        next_frame().await
    }
}
