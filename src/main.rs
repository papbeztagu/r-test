use macroquad::prelude::*;

const CIRCLE_SPEED: f32 = 4.0;

#[macroquad::main("My game")]
async fn main() {
    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;

    loop {
        clear_background(DARKPURPLE);

        if is_key_down(KeyCode::Right) {
            x += 1.0 * CIRCLE_SPEED;
        }
        if is_key_down(KeyCode::Left) {
            x -= 1.0 * CIRCLE_SPEED;
        }
        if is_key_down(KeyCode::Down) {
            y += 1.0 * CIRCLE_SPEED;
        }
        if is_key_down(KeyCode::Up) {
            y -= 1.0 * CIRCLE_SPEED;
        }

        draw_circle(x, y, 16.0, YELLOW);

        next_frame().await
    }
}
