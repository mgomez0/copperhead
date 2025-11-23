pub const FRAME_WIDTH: u8 = 128;
pub const FRAME_HEIGHT: u8 = 64;
pub const FEED_SNEK: u32 = 50;

pub enum PixelState {
    Empty = 0,
    Body = 1,
    Food = 2,
}

#[derive(Default, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    #[default]
    Right,
}

#[derive(Default, Debug)]
pub struct GameState {
    pub score: u32,
    pub feed_counter: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct FrameBuffer {
    pub pixels: [u8; 128 * 64],
}

impl Default for FrameBuffer {
    fn default() -> Self {
        Self {
            pixels: [0u8; (128 * 64)],
        }
    }
}

impl FrameBuffer {
    pub fn clear(&mut self) {
        for pixel in self.pixels.iter_mut() {
            *pixel = 0;
        }
    }
}

#[derive(Debug)]
pub struct Snake {
    pub body: Vec<(u8, u8)>,
    pub direction: Direction,
}

impl Default for Snake {
    fn default() -> Self {
        Self {
            body: vec![(FRAME_WIDTH / 2, FRAME_HEIGHT / 2)],
            direction: Direction::Right,
        }
    }
}

#[derive(Default, Debug)]
pub struct Game {
    pub frame: FrameBuffer,
    pub snek: Snake,
    pub game_state: GameState,
}

impl Game {
    pub fn new() -> Self {
        Default::default()
    }
}
