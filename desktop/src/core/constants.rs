pub const TILE_SIZE: i32 = 12;
pub const SCREEN_WIDTH: i32 = 480;
pub const SCREEN_HEIGHT: i32 = 272;
pub const HUD_HEIGHT: i32 = 17;
pub const MAX_LEVEL: usize = 11;

pub const NORMAL_SIZE: i32 = 12;
pub const HALF_NORMAL_SIZE: i32 = 6;
pub const ENLARGED_SIZE: i32 = 16;
pub const HALF_ENLARGED_SIZE: i32 = 8;

pub const JUMP_STRENGTH: i32 = -67;
pub const JUMP_BONUS_STRENGTH: i32 = -80;

pub const NORMAL_GRAVITY_ACCELL: i32 = 4;
pub const LARGE_GRAVITY_ACCELL: i32 = 3;
pub const NORMAL_MAX_GRAVITY: i32 = 80;
pub const LARGE_MAX_GRAVITY: i32 = 38;

pub const UWATER_MAX_GRAVITY: i32 = 42;
pub const UWATER_GRAVITY_ACCELL: i32 = 6;
pub const UWATER_LARGE_MAX_GRAVITY: i32 = -30;
pub const LARGE_UWATER_GRAVITY_ACCELL: i32 = -2;
pub const BASE_GRAVITY: i32 = 10;

pub const MAX_TOTAL_SPEED: i32 = 150;
pub const HORZ_ACCELL: i32 = 6;
pub const FRICTION_DECELL: i32 = 4;
pub const MAX_HORZ_SPEED: i32 = 50;
pub const MAX_HORZ_BONUS_SPEED: i32 = 100;

pub const MIN_BOUNCE_SPEED: i32 = 10;
pub const ROOF_COLLISION_SPEED: i32 = 20;
pub const BONUS_DURATION: i32 = 300;
pub const POPPED_FRAMES: i32 = 7;
pub const THIN_TILE_SIZE: i32 = 4;
pub const MOVEMENT_STEP_DIVISOR: i32 = 10;
pub const MAX_PLACEMENT_OFFSET: i32 = 64;

pub const RING_POINTS: u32 = 500;
pub const GEM_POINTS: u32 = 200;
pub const LIFE_POINTS: u32 = 1000;
pub const EXIT_POINTS: u32 = 5000;

pub const TILE_FLAG_WATER: u8 = 0x40;
pub const TILE_ID_MASK: u8 = 0x3f;
pub const TILE_DB_LEN: u8 = 55;

// Tile IDs
pub const TILE_CHECKPOINT: u8 = 7;
pub const TILE_CHECKPOINT_ON: u8 = 8;
pub const TILE_EXIT: u8 = 9;
pub const TILE_EXTRA_LIFE: u8 = 29;
pub const TILE_SPEED_BONUS: u8 = 38;
pub const TILE_DEFLATOR_FLOOR: u8 = 39;
pub const TILE_DEFLATOR_LEFT_WALL: u8 = 40;
pub const TILE_DEFLATOR_CEILING: u8 = 41;
pub const TILE_DEFLATOR_RIGHT_WALL: u8 = 42;
pub const TILE_INFLATOR_FLOOR: u8 = 43;
pub const TILE_INFLATOR_LEFT_WALL: u8 = 44;
pub const TILE_INFLATOR_CEILING: u8 = 45;
pub const TILE_INFLATOR_RIGHT_WALL: u8 = 46;
pub const TILE_GRAVITY_FLOOR: u8 = 47;
pub const TILE_GRAVITY_LEFT_WALL: u8 = 48;
pub const TILE_GRAVITY_CEILING: u8 = 49;
pub const TILE_GRAVITY_RIGHT_WALL: u8 = 50;
pub const TILE_JUMP_FLOOR: u8 = 51;
pub const TILE_JUMP_LEFT_WALL: u8 = 52;
pub const TILE_JUMP_CEILING: u8 = 53;
pub const TILE_JUMP_RIGHT_WALL: u8 = 54;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MoveDir;
impl MoveDir {
    pub const LEFT: u8 = 1;
    pub const RIGHT: u8 = 2;
    pub const DOWN: u8 = 4;
    pub const UP: u8 = 8;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BallState {
    #[default]
    Normal = 0,
    Dead = 1,
    Popped = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SizeState {
    #[default]
    Small = 0,
    Large = 1,
}

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub x_pos: i32,
    pub y_pos: i32,
    pub prev_x: i32,
    pub prev_y: i32,
    pub global_ball_x: i32,
    pub global_ball_y: i32,
    pub x_speed: i32,
    pub y_speed: i32,
    pub direction: u8,
    pub ball_size: i32,
    pub half_ball_size: i32,
    pub jump_offset: i32,
    pub ball_state: BallState,
    pub size_state: SizeState,
    pub grounded_flag: bool,
    pub cd_rubber_flag: bool,
    pub cd_ramp_flag: bool,
    pub speed_bonus_cntr: i32,
    pub grav_bonus_cntr: i32,
    pub jump_bonus_cntr: i32,
    pub pop_cntr: i32,
    pub slide_cntr: i32,
    pub is_in_water: bool,
    pub grounded_timer: i32,
}
