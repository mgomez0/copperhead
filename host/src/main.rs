use shared::*;
use std::thread;

use bytemuck::cast_slice;
use crossterm::event::{Event, KeyCode, poll, read};
use serialport::new;

use rand::{prelude::*, random_range};

fn main() {
    if let Err(e) = run() {
        println!("Error: {}", e);
    }
}

fn map_2d_to_1d((x, y): (u8, u8)) -> usize {
    (y * FRAME_WIDTH + x) as usize
}

fn send_frame(port: &mut dyn serialport::SerialPort, frame: &FrameBuffer) -> Result<(), String> {
    let bytes: &[u8] = cast_slice(frame.pixels.as_ref());
    port.write_all(bytes)
        .map_err(|e| format!("failed to write to serial port: {}", e))?;
    Ok(())
}

fn process_input(game: &mut Game) -> Result<(), String> {
    // Process keyboard input
    if poll(std::time::Duration::from_millis(100)).unwrap()
        && let Event::Key(key_event) = read().map_err(|e| format!("failed to read input: {}", e))?
    {
        match key_event.code {
            KeyCode::Up => game.snek.direction = Direction::Up,
            KeyCode::Down => game.snek.direction = Direction::Down,
            KeyCode::Left => game.snek.direction = Direction::Left,
            KeyCode::Right => game.snek.direction = Direction::Right,
            _ => {}
        }
    }

    Ok(())
}

fn render_frame(game: &mut Game) -> FrameBuffer {
    let frame = &mut game.frame;
    frame.clear();

    for segment in &game.snek.body {
        frame.pixels[map_2d_to_1d(*segment)] = PixelState::Body as u8;
    }

    if game.game_state.feed_counter == FEED_SNEK {
        let food_x = random_range(0..FRAME_WIDTH as i32) as u8;
        let food_y = random_range(0..FRAME_HEIGHT as i32) as u8;
        frame.pixels[map_2d_to_1d((food_x, food_y))] = PixelState::Food as u8;
        game.game_state.feed_counter = 0;
    } else {
        game.game_state.feed_counter += 1;
    }
    *frame
}

fn eat_food(game: &mut Game) {
    let body = &mut game.snek.body;
    if let Some(head) = body.first() {
        let head_pixel = game.frame.pixels[map_2d_to_1d(*head)];
        if head_pixel == PixelState::Food as u8 {
            // Simulate eating food
            game.game_state.score += 1;
            // Grow the snake
            body.push(*body.last().unwrap());
        }
    }
}

fn collision_detection(game: &Game) -> bool {
    if let Some(head) = game.snek.body.first() {
        // Check wall collisions
        if head.0 == 0 || head.0 >= FRAME_WIDTH || head.1 == 0 || head.1 >= FRAME_HEIGHT {
            return true;
        }
        // Check self-collisions
        if game.snek.body[1..].contains(head) {
            return true;
        }
    }
    false
}

fn tick(game: &mut Game) {
    // Update game state
    let head = game.snek.body[0];
    let new_head = match game.snek.direction {
        Direction::Up => (head.0, head.1.saturating_sub(1)),
        Direction::Down => (head.0, head.1.saturating_add(1)),
        Direction::Left => (head.0.saturating_sub(1), head.1),
        Direction::Right => (head.0.saturating_add(1), head.1),
    };
    game.snek.body.insert(0, new_head);
    game.snek.body.pop();
}

fn run() -> Result<(), String> {
    let mut game = Game::new();
    let serial_port = new("/dev/tty.usbmodem987654321", 115_200);
    let mut port = serial_port
        .open()
        .map_err(|e| format!("failed to open serial port: {}", e))?;

    loop {
        let _ = process_input(&mut game);
        tick(&mut game);
        eat_food(&mut game);
        if collision_detection(&game) {
            println!("Game Over! Final Score: {}", game.game_state.score);
            break;
        }
        render_frame(&mut game);
        send_frame(&mut *port, &game.frame)?;
        thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(())
}
