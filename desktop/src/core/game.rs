use std::collections::HashMap;
use std::path::PathBuf;

use super::audio::Audio;
use super::constants::{
    BallState, EXIT_POINTS, GEM_POINTS, HUD_HEIGHT, LIFE_POINTS, MAX_LEVEL, MoveDir, Player,
    RING_POINTS, SCREEN_HEIGHT, SCREEN_WIDTH, SizeState, TILE_SIZE,
};
use super::input::{Btn, Input};
use super::level::{LevelData, load_level, set_tile_id, update_moving_objects};
use super::physics::{PhysicsHooks, player_init, player_update, release_dir, set_dir};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Splash,
    Menu,
    LevelSelect,
    Game,
    HighScore,
    Instructions,
    Complete,
    GameOver,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExitState {
    Closed,
    Waiting,
    Opening,
    Open,
}

#[derive(Clone, Copy, Debug)]
pub enum GameEffect {
    Pop(i32, i32),
    Pickup(i32, i32),
    Checkpoint(i32, i32),
    Hoop(i32, i32),
}

pub struct Game {
    pub state: GameState,
    pub menu_sel: usize, // 0 continue, 1 new, 2 levels, 3 scores, 4 help
    pub selected_level: usize,
    pub level: Option<LevelData>,
    pub player: Player,
    pub num_rings: u32,
    pub score: u32,
    pub num_lives: i32,
    pub invincible: bool,
    pub saved_in_progress: bool,
    pub new_best: bool,
    pub instruction_page: usize,
    pub best_level: usize,
    pub best_score: u32,
    pub exit_offset: i32,
    pub exit_state: ExitState,
    pub respawn: (i32, i32),
    pub respawn_size: SizeState,
    pub cam_x: i32,
    pub cam_y: i32,
    pub cam_init: bool,
    pub cam_snap: bool,
    pub jump_buffer: i32,
    pub level_cache: HashMap<usize, LevelData>,
    pub input: Input,
    pub audio: Audio,
    pub pending_effects: Vec<GameEffect>,
}

struct HookBridge<'a> {
    invincible: bool,
    num_lives: &'a mut i32,
    score: &'a mut u32,
    num_rings: &'a mut u32,
    exit_state: &'a mut ExitState,
    game_state: &'a mut GameState,
    respawn: &'a mut (i32, i32),
    respawn_size: &'a mut SizeState,
    selected_level: usize,
    best_level: &'a mut usize,
    best_score: &'a mut u32,
    new_best: &'a mut bool,
    audio: &'a Audio,
    effects: &'a mut Vec<GameEffect>,
}

impl<'a> PhysicsHooks for HookBridge<'a> {
    fn invincible(&self) -> bool {
        self.invincible
    }
    fn on_pop(&mut self, x: i32, y: i32) {
        self.audio.play_pop();
        self.effects.push(GameEffect::Pop(x, y));
    }
    fn on_pickup(&mut self, x: i32, y: i32) {
        self.audio.play_pickup();
        self.effects.push(GameEffect::Pickup(x, y));
    }
    fn on_hoop(&mut self) {
        self.audio.play_hoop();
    }
    fn add_score(&mut self, n: u32) {
        *self.score += n;
    }
    fn set_respawn(&mut self, x: i32, y: i32, size: SizeState) {
        *self.respawn = (x, y);
        *self.respawn_size = size;
        *self.score += GEM_POINTS;
        self.audio.play_pickup();
        self.effects.push(GameEffect::Checkpoint(x * TILE_SIZE + 6, y * TILE_SIZE + 6));
    }
    fn extra_life(&mut self, x: i32, y: i32) {
        *self.score += LIFE_POINTS;
        if *self.num_lives < 5 {
            *self.num_lives += 1;
        }
        self.audio.play_pickup();
        self.effects.push(GameEffect::Pickup(x, y));
    }
    fn ring_collected(&mut self, lvl: &mut LevelData, x: i32, y: i32, id: u8) {
        match id {
            13 => { set_tile_id(lvl, x, y, 17); set_tile_id(lvl, x, y + 1, 18); }
            14 => { set_tile_id(lvl, x, y, 18); set_tile_id(lvl, x, y - 1, 17); }
            15 => { set_tile_id(lvl, x, y, 19); set_tile_id(lvl, x + 1, y, 20); }
            16 => { set_tile_id(lvl, x, y, 20); set_tile_id(lvl, x - 1, y, 19); }
            21 => { set_tile_id(lvl, x, y, 25); set_tile_id(lvl, x, y + 1, 26); }
            22 => { set_tile_id(lvl, x, y, 26); set_tile_id(lvl, x, y - 1, 25); }
            23 => { set_tile_id(lvl, x, y, 27); set_tile_id(lvl, x + 1, y, 28); }
            24 => { set_tile_id(lvl, x, y, 28); set_tile_id(lvl, x - 1, y, 27); }
            _ => {}
        }
        *self.score += RING_POINTS;
        *self.num_rings += 1;
        self.audio.play_hoop();
        self.effects.push(GameEffect::Hoop(x * TILE_SIZE + 6, y * TILE_SIZE + 6));
    }
    fn exit_is_open(&self) -> bool {
        *self.exit_state == ExitState::Open
    }
    fn complete_level(&mut self) {
        if *self.game_state != GameState::Game {
            return;
        }
        *self.score += EXIT_POINTS;
        let mut changed = false;
        if self.selected_level > *self.best_level {
            *self.best_level = self.selected_level;
            changed = true;
        }
        if *self.score > *self.best_score {
            *self.best_score = *self.score;
            *self.new_best = true;
            changed = true;
        }
        if changed {
            save_records_to_disk(*self.best_level, *self.best_score);
        }
        *self.game_state = GameState::Complete;
    }
    fn dec_life(&mut self) {
        *self.num_lives -= 1;
    }
}

fn save_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("bounce-zero").join("records.txt"))
}

fn load_records_from_disk() -> (usize, u32) {
    let Some(path) = save_path() else {
        return (1, 0);
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return (1, 0);
    };
    let mut best_level = 1usize;
    let mut best_score = 0u32;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("best_level=") {
            best_level = v.trim().parse().unwrap_or(1).clamp(1, MAX_LEVEL);
        } else if let Some(v) = line.strip_prefix("best_score=") {
            best_score = v.trim().parse().unwrap_or(0);
        }
    }
    (best_level, best_score)
}

fn save_records_to_disk(best_level: usize, best_score: u32) {
    let Some(path) = save_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content = format!("best_level={best_level}\nbest_score={best_score}\n");
    let _ = std::fs::write(path, content);
}

impl Game {
    pub fn new() -> Self {
        let (best_level, best_score) = load_records_from_disk();
        Self {
            state: GameState::Splash,
            menu_sel: 1,
            selected_level: 1,
            level: None,
            player: Player::default(),
            num_rings: 0,
            score: 0,
            num_lives: 3,
            invincible: false,
            saved_in_progress: false,
            new_best: false,
            instruction_page: 0,
            best_level,
            best_score,
            exit_offset: 0,
            exit_state: ExitState::Closed,
            respawn: (0, 0),
            respawn_size: SizeState::Small,
            cam_x: 0,
            cam_y: 0,
            cam_init: false,
            cam_snap: false,
            jump_buffer: 0,
            level_cache: HashMap::new(),
            input: Input::new(),
            audio: Audio::new(),
            pending_effects: Vec::new(),
        }
    }

    pub fn save_records(&mut self) {
        let mut changed = false;
        if self.selected_level > self.best_level {
            self.best_level = self.selected_level;
            changed = true;
        }
        if self.score > self.best_score {
            self.best_score = self.score;
            self.new_best = true;
            changed = true;
        }
        if changed {
            save_records_to_disk(self.best_level, self.best_score);
        }
    }

    pub fn ensure_level(&mut self, n: usize) -> Option<LevelData> {
        if let Some(cached) = self.level_cache.get(&n) {
            return Some(cached.clone());
        }
        let lvl = load_level(n)?;
        self.level_cache.insert(n, lvl.clone());
        Some(lvl)
    }

    pub fn start_level(&mut self, n: usize, fresh: bool) {
        let Some(mut lvl) = self.ensure_level(n) else {
            return;
        };
        self.selected_level = n;
        self.num_rings = 0;
        if fresh {
            self.score = 0;
            self.num_lives = 3;
            self.new_best = false;
            self.saved_in_progress = true;
        }
        self.exit_offset = 0;
        self.exit_state = ExitState::Closed;
        self.respawn = (lvl.start_tile_x, lvl.start_tile_y);
        let size = if lvl.ball_size == 0 { SizeState::Small } else { SizeState::Large };
        self.respawn_size = size;
        player_init(&mut self.player, lvl.start_pos_x, lvl.start_pos_y, size, &mut lvl);
        self.level = Some(lvl);
        self.cam_init = false;
        self.cam_snap = true;
        self.jump_buffer = 0;
        self.state = GameState::Game;
    }

    pub fn is_level_small(&self) -> bool {
        let Some(lvl) = &self.level else { return true; };
        let game_h = SCREEN_HEIGHT - HUD_HEIGHT;
        lvl.height * TILE_SIZE < game_h
    }

    pub fn calc_camera(&mut self) {
        let Some(lvl) = &self.level else { return; };
        let view_w = SCREEN_WIDTH;
        let game_h = SCREEN_HEIGHT - HUD_HEIGHT;
        let mut cx = self.player.x_pos - view_w / 2;
        if !self.cam_init {
            self.cam_y = self.player.y_pos - game_h / 2;
            self.cam_init = true;
        }
        let small = lvl.height * TILE_SIZE < game_h;
        if !small {
            let top = (game_h * 30) / 100;
            let bottom = game_h - top;
            let sy = self.player.y_pos - self.cam_y;
            if sy < top {
                self.cam_y = self.player.y_pos - top;
            } else if sy > bottom {
                self.cam_y = self.player.y_pos - bottom;
            }
        }
        let max_x = lvl.width * TILE_SIZE - view_w;
        let max_y = lvl.height * TILE_SIZE - game_h;
        if cx < 0 || max_x <= 0 {
            cx = 0;
        } else if cx > max_x {
            cx = max_x;
        }
        let cy = if small {
            -((game_h - lvl.height * TILE_SIZE) / 2)
        } else {
            let mut cy = self.cam_y;
            if cy < 0 { cy = 0; }
            if max_y > 0 && cy > max_y { cy = max_y; }
            cy
        };
        self.cam_x = cx;
        self.cam_y = cy;
    }

    pub fn exit_visible(&self) -> bool {
        let Some(lvl) = &self.level else { return false; };
        let view_w = SCREEN_WIDTH;
        let game_h = SCREEN_HEIGHT - HUD_HEIGHT;
        let ex = lvl.exit_pos_x * TILE_SIZE;
        let ey = lvl.exit_pos_y * TILE_SIZE;
        ex < self.cam_x + view_w && ex + 24 > self.cam_x && ey < self.cam_y + game_h && ey + 24 > self.cam_y
    }

    pub fn update_fixed(&mut self) {
        if self.state != GameState::Game || self.level.is_none() {
            return;
        }

        if self.input.consume_pressed(Btn::LEFT) || self.input.held(Btn::LEFT) {
            set_dir(&mut self.player, MoveDir::LEFT);
        }
        if self.input.consume_released(Btn::LEFT) || !self.input.held(Btn::LEFT) {
            release_dir(&mut self.player, MoveDir::LEFT);
        }
        if self.input.consume_pressed(Btn::RIGHT) || self.input.held(Btn::RIGHT) {
            set_dir(&mut self.player, MoveDir::RIGHT);
        }
        if self.input.consume_released(Btn::RIGHT) || !self.input.held(Btn::RIGHT) {
            release_dir(&mut self.player, MoveDir::RIGHT);
        }

        let jump_pressed = self.input.consume_pressed(Btn::CROSS) || self.input.consume_pressed(Btn::UP);
        let jump_held = self.input.held(Btn::CROSS) || self.input.held(Btn::UP);
        if jump_pressed {
            self.jump_buffer = 7;
        } else if jump_held {
            self.jump_buffer = self.jump_buffer.max(2);
        }

        if self.jump_buffer > 0 {
            set_dir(&mut self.player, MoveDir::UP);
            self.jump_buffer -= 1;
        } else {
            release_dir(&mut self.player, MoveDir::UP);
        }

        let old_respawn = self.respawn;
        {
            let lvl = self.level.as_mut().unwrap();
            let mut hooks = HookBridge {
                invincible: self.invincible,
                num_lives: &mut self.num_lives,
                score: &mut self.score,
                num_rings: &mut self.num_rings,
                exit_state: &mut self.exit_state,
                game_state: &mut self.state,
                respawn: &mut self.respawn,
                respawn_size: &mut self.respawn_size,
                selected_level: self.selected_level,
                best_level: &mut self.best_level,
                best_score: &mut self.best_score,
                new_best: &mut self.new_best,
                audio: &self.audio,
                effects: &mut self.pending_effects,
            };
            player_update(&mut self.player, lvl, &mut hooks);
            if self.respawn != old_respawn {
                set_tile_id(lvl, old_respawn.0, old_respawn.1, 8);
                set_tile_id(lvl, self.respawn.0, self.respawn.1, 8);
            }
        }

        if (self.player.direction & MoveDir::UP) == 0 && !jump_held {
            self.jump_buffer = 0;
        }

        if self.player.ball_state == BallState::Dead {
            if self.num_lives < 0 {
                self.save_records();
                self.saved_in_progress = false;
                self.state = GameState::GameOver;
            } else {
                let sz = self.respawn_size;
                let half = if sz == SizeState::Small { 6 } else { 8 };
                let lvl = self.level.as_mut().unwrap();
                player_init(
                    &mut self.player,
                    self.respawn.0 * TILE_SIZE + half,
                    self.respawn.1 * TILE_SIZE + half,
                    sz,
                    lvl,
                );
                self.cam_init = false;
                self.cam_snap = true;
                self.jump_buffer = 0;
                self.input.reset_edges();
            }
        }

        if let Some(lvl) = self.level.as_mut() {
            update_moving_objects(lvl);
            if self.num_rings >= lvl.total_rings && self.exit_state == ExitState::Closed {
                self.exit_state = ExitState::Waiting;
            }
        }

        self.calc_camera();
        if self.exit_state == ExitState::Waiting && self.exit_visible() {
            self.exit_state = ExitState::Opening;
        }
        if self.exit_state == ExitState::Opening && self.exit_visible() {
            self.exit_offset += 4;
            if self.exit_offset >= 24 {
                self.exit_offset = 24;
                self.exit_state = ExitState::Open;
            }
        }

        if self.input.consume_pressed(Btn::L) && self.input.held(Btn::R) {
            self.invincible = !self.invincible;
            self.audio.play_hoop();
        }
        if self.input.consume_pressed(Btn::START) || self.input.consume_pressed(Btn::CIRCLE) {
            self.saved_in_progress = true;
            self.state = GameState::Menu;
            self.menu_sel = 0;
        }
    }

    pub fn menu_nav(&mut self, up: bool, down: bool, select: bool) {
        if self.menu_sel == 0 && !self.saved_in_progress {
            self.menu_sel = 1;
        }
        if up && self.menu_sel > 0 {
            self.menu_sel -= 1;
            if self.menu_sel == 0 && !self.saved_in_progress {
                self.menu_sel = 1;
            }
        }
        if down && self.menu_sel < 4 {
            self.menu_sel += 1;
        }
        if select {
            match self.menu_sel {
                0 if self.saved_in_progress => self.state = GameState::Game,
                1 => self.start_level(1, true),
                2 => self.state = GameState::LevelSelect,
                3 => self.state = GameState::HighScore,
                4 => {
                    self.instruction_page = 0;
                    self.state = GameState::Instructions;
                }
                _ => {}
            }
        }
    }
}

pub const INSTRUCTIONS: [&str; 6] = [
    "Left/Right arrows or A/D to move. Space or Up to bounce higher. Enter selects, Esc/P pauses. Collect all rings to open the exit door.",
    "Blue blocks are bouncy. Red bricks are solid. Avoid spikes! Pause anytime with Esc or P.",
    "Rings: jump through hoops to collect 500 pts. Gems (200 pts) set your checkpoint. Extra life ball gives 1000 pts.",
    "Size matters: big ball bounces lower but floats in water! Small rings block the big ball. Use purple/green flowers to shrink/grow.",
    "Bonuses: yellow chevrons = speed, blue vortex = flip gravity, orange spring = boost jump. All last 300 ticks.",
    "Finish all 11 levels. Exit gives 5000 pts. Press Q+E in-game to toggle invincibility. Good luck!",
];
