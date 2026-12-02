use std::collections::HashSet;

pub struct Btn;
impl Btn {
    pub const LEFT: u32 = 1;
    pub const RIGHT: u32 = 2;
    pub const UP: u32 = 4;
    pub const CROSS: u32 = 8;
    pub const START: u32 = 16;
    pub const CIRCLE: u32 = 32;
    pub const L: u32 = 64;
    pub const R: u32 = 128;
    pub const DOWN: u32 = 256;
}

#[derive(Default)]
pub struct Input {
    pub held_mask: u32,
    pressed: HashSet<u32>,
    released: HashSet<u32>,
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn map_key(key: &str) -> Option<u32> {
        match key.to_ascii_lowercase().as_str() {
            "left" | "arrowleft" | "a" => Some(Btn::LEFT),
            "right" | "arrowright" | "d" => Some(Btn::RIGHT),
            "up" | "arrowup" | "w" => Some(Btn::UP),
            "down" | "arrowdown" | "s" => Some(Btn::DOWN),
            "space" | " " | "enter" | "return" | "z" => Some(Btn::CROSS),
            "escape" | "x" | "backspace" => Some(Btn::CIRCLE),
            "p" => Some(Btn::START),
            "q" => Some(Btn::L),
            "e" => Some(Btn::R),
            _ => None,
        }
    }

    pub fn key_down(&mut self, key: &str) {
        if let Some(b) = Self::map_key(key) {
            self.press(b);
        }
    }

    pub fn key_up(&mut self, key: &str) {
        if let Some(b) = Self::map_key(key) {
            self.release(b);
        }
    }

    pub fn press(&mut self, btn: u32) {
        if (self.held_mask & btn) == 0 {
            self.pressed.insert(btn);
        }
        self.held_mask |= btn;
    }

    pub fn release(&mut self, btn: u32) {
        if (self.held_mask & btn) != 0 {
            self.held_mask &= !btn;
            self.released.insert(btn);
        }
    }

    pub fn clear_all(&mut self) {
        self.held_mask = 0;
        self.pressed.clear();
        self.released.clear();
    }

    pub fn held(&self, b: u32) -> bool {
        (self.held_mask & b) != 0
    }

    pub fn pressed_now(&self, b: u32) -> bool {
        self.pressed.contains(&b)
    }

    pub fn consume_pressed(&mut self, b: u32) -> bool {
        self.pressed.remove(&b)
    }

    pub fn consume_released(&mut self, b: u32) -> bool {
        self.released.remove(&b)
    }

    pub fn end_frame(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }

    pub fn reset_edges(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }
}
