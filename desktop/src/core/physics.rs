use super::constants::{
    BASE_GRAVITY, BONUS_DURATION, ENLARGED_SIZE, FRICTION_DECELL, HALF_ENLARGED_SIZE,
    HALF_NORMAL_SIZE, HORZ_ACCELL, JUMP_BONUS_STRENGTH, JUMP_STRENGTH, LARGE_GRAVITY_ACCELL,
    LARGE_MAX_GRAVITY, LARGE_UWATER_GRAVITY_ACCELL, MAX_HORZ_BONUS_SPEED, MAX_HORZ_SPEED,
    MAX_PLACEMENT_OFFSET, MAX_TOTAL_SPEED, MIN_BOUNCE_SPEED, MOVEMENT_STEP_DIVISOR, MoveDir,
    NORMAL_GRAVITY_ACCELL, NORMAL_MAX_GRAVITY, NORMAL_SIZE, POPPED_FRAMES, Player,
    ROOF_COLLISION_SPEED, SizeState, THIN_TILE_SIZE, TILE_CHECKPOINT, TILE_DB_LEN,
    TILE_DEFLATOR_CEILING, TILE_DEFLATOR_FLOOR, TILE_DEFLATOR_LEFT_WALL, TILE_DEFLATOR_RIGHT_WALL,
    TILE_EXIT, TILE_EXTRA_LIFE, TILE_FLAG_WATER, TILE_GRAVITY_CEILING, TILE_GRAVITY_FLOOR,
    TILE_GRAVITY_LEFT_WALL, TILE_GRAVITY_RIGHT_WALL, TILE_ID_MASK, TILE_INFLATOR_CEILING,
    TILE_INFLATOR_FLOOR, TILE_INFLATOR_LEFT_WALL, TILE_INFLATOR_RIGHT_WALL, TILE_JUMP_CEILING,
    TILE_JUMP_FLOOR, TILE_JUMP_LEFT_WALL, TILE_JUMP_RIGHT_WALL, TILE_SIZE, TILE_SPEED_BONUS,
    UWATER_GRAVITY_ACCELL, UWATER_LARGE_MAX_GRAVITY, UWATER_MAX_GRAVITY, BallState,
};
use super::level::{LevelData, find_moving_object_at, set_tile_id, tile_raw_at};
use super::masks::{LARGE_BALL_DATA, SMALL_BALL_DATA, TRI_TILE_DATA};

pub trait PhysicsHooks {
    fn invincible(&self) -> bool;
    fn on_pop(&mut self, x: i32, y: i32);
    fn on_pickup(&mut self, x: i32, y: i32);
    fn on_hoop(&mut self);
    fn add_score(&mut self, n: u32);
    fn set_respawn(&mut self, x: i32, y: i32, size: SizeState);
    fn extra_life(&mut self, x: i32, y: i32);
    fn ring_collected(&mut self, lvl: &mut LevelData, x: i32, y: i32, id: u8);
    fn exit_is_open(&self) -> bool;
    fn complete_level(&mut self);
    fn dec_life(&mut self);
}

struct ProbeHooks;
impl PhysicsHooks for ProbeHooks {
    fn invincible(&self) -> bool { false }
    fn on_pop(&mut self, _x: i32, _y: i32) {}
    fn on_pickup(&mut self, _x: i32, _y: i32) {}
    fn on_hoop(&mut self) {}
    fn add_score(&mut self, _n: u32) {}
    fn set_respawn(&mut self, _x: i32, _y: i32, _size: SizeState) {}
    fn extra_life(&mut self, _x: i32, _y: i32) {}
    fn ring_collected(&mut self, _lvl: &mut LevelData, _x: i32, _y: i32, _id: u8) {}
    fn exit_is_open(&self) -> bool { false }
    fn complete_level(&mut self) {}
    fn dec_life(&mut self) {}
}

pub fn player_init(p: &mut Player, x: i32, y: i32, size: SizeState, lvl: &mut LevelData) {
    p.x_pos = x;
    p.y_pos = y;
    p.prev_x = x;
    p.prev_y = y;
    p.global_ball_x = 0;
    p.global_ball_y = 0;
    p.x_speed = 0;
    p.y_speed = 0;
    p.direction = 0;
    p.jump_offset = 0;
    p.ball_state = BallState::Normal;
    p.size_state = size;
    if size == SizeState::Small {
        p.ball_size = NORMAL_SIZE;
        p.half_ball_size = HALF_NORMAL_SIZE;
    } else {
        p.ball_size = ENLARGED_SIZE;
        p.half_ball_size = HALF_ENLARGED_SIZE;
    }
    p.grounded_flag = false;
    p.cd_rubber_flag = false;
    p.cd_ramp_flag = false;
    p.speed_bonus_cntr = 0;
    p.grav_bonus_cntr = 0;
    p.jump_bonus_cntr = 0;
    p.pop_cntr = 0;
    p.slide_cntr = 0;
    p.is_in_water = false;
    p.grounded_timer = 0;

    if size == SizeState::Large && !find_free_spot(p, lvl) {
        p.size_state = SizeState::Small;
        p.ball_size = NORMAL_SIZE;
        p.half_ball_size = HALF_NORMAL_SIZE;
        find_free_spot(p, lvl);
    }
}

pub fn set_dir(p: &mut Player, d: u8) {
    if d == MoveDir::LEFT || d == MoveDir::RIGHT || d == MoveDir::UP {
        p.direction |= d;
    }
}

pub fn release_dir(p: &mut Player, d: u8) {
    if d == MoveDir::LEFT || d == MoveDir::RIGHT || d == MoveDir::UP {
        p.direction &= !d;
    }
}

fn clamp_speed(p: &mut Player) {
    p.y_speed = p.y_speed.clamp(-MAX_TOTAL_SPEED, MAX_TOTAL_SPEED);
    p.x_speed = p.x_speed.clamp(-MAX_TOTAL_SPEED, MAX_TOTAL_SPEED);
}

fn rect_collide(x1: i32, y1: i32, x2: i32, y2: i32, rx1: i32, ry1: i32, rx2: i32, ry2: i32) -> bool {
    x1 <= rx2 && y1 <= ry2 && rx1 <= x2 && ry1 <= y2
}

fn clip_bound(rel: i32, size: i32) -> (i32, i32) {
    if rel >= 0 {
        (rel, TILE_SIZE)
    } else {
        (0, size + rel)
    }
}

fn square_collide(p: &Player, row: i32, col: i32) -> bool {
    let i = col * 12;
    let j = row * 12;
    let k = p.global_ball_x - i;
    let m = p.global_ball_y - j;
    let (xs, mut xe) = if k >= 0 { (k, 12) } else { (0, p.ball_size + k) };
    let (ys, mut ye) = if m >= 0 { (m, 12) } else { (0, p.ball_size + m) };
    if xe > 12 { xe = 12; }
    if ye > 12 { ye = 12; }

    for b3 in xs..xe {
        for b in ys..ye {
            let by = b - m;
            let bx = b3 - k;
            if by >= 0 && by < p.ball_size && bx >= 0 && bx < p.ball_size {
                let hit = if p.ball_size == 16 {
                    LARGE_BALL_DATA[by as usize][bx as usize] != 0
                } else {
                    SMALL_BALL_DATA[by as usize][bx as usize] != 0
                };
                if hit {
                    return true;
                }
            }
        }
    }
    false
}

fn redirect_ball(p: &mut Player, id: u8) {
    let old = p.x_speed;
    match id {
        35 => { p.x_speed = if p.x_speed > -p.y_speed { p.x_speed } else { p.y_speed }; p.y_speed = old; }
        37 => { p.x_speed = if -p.x_speed > p.y_speed { p.x_speed } else { p.y_speed }; p.y_speed = old; }
        34 => { p.x_speed = if p.x_speed < p.y_speed { p.x_speed } else { -p.y_speed }; p.y_speed = -old; }
        36 => { p.x_speed = if p.x_speed > p.y_speed { p.x_speed } else { -p.y_speed }; p.y_speed = -old; }
        31 => { p.x_speed = if p.x_speed > -p.y_speed { p.x_speed } else { p.y_speed >> 1 }; p.y_speed = old; }
        33 => { p.x_speed = if -p.x_speed > p.y_speed { p.x_speed } else { p.y_speed >> 1 }; p.y_speed = old; }
        30 => { p.x_speed = if p.x_speed < p.y_speed { p.x_speed } else { -(p.y_speed >> 1) }; p.y_speed = -old; }
        32 => { p.x_speed = if p.x_speed > p.y_speed { p.x_speed } else { -(p.y_speed >> 1) }; p.y_speed = -old; }
        _ => {}
    }
}

fn triangle_collide(p: &mut Player, row: i32, col: i32, id: u8) -> bool {
    let i = col * TILE_SIZE;
    let j = row * TILE_SIZE;
    let k = p.global_ball_x - i;
    let m = p.global_ball_y - j;
    let (b1, b2) = match id {
        30 | 34 => (11, 11),
        31 | 35 => (0, 11),
        33 | 37 => (11, 0),
        _ => (0, 0),
    };
    let (b3, mut n) = clip_bound(k, p.ball_size);
    let (b4, mut i1) = clip_bound(m, p.ball_size);
    if n > TILE_SIZE { n = TILE_SIZE; }
    if i1 > TILE_SIZE { i1 = TILE_SIZE; }

    for b5 in b3..n {
        for b in b4..i1 {
            let by = b - m;
            let bx = b5 - k;
            if by >= 0 && by < p.ball_size && bx >= 0 && bx < p.ball_size {
                let tri = TRI_TILE_DATA[(b - b2).unsigned_abs() as usize][(b5 - b1).unsigned_abs() as usize];
                let ball = if p.ball_size == ENLARGED_SIZE {
                    LARGE_BALL_DATA[by as usize][bx as usize]
                } else {
                    SMALL_BALL_DATA[by as usize][bx as usize]
                };
                if (tri & ball) != 0 {
                    if !p.grounded_flag {
                        redirect_ball(p, id);
                    }
                    return true;
                }
            }
        }
    }
    false
}

fn thin_collide(p: &Player, row: i32, col: i32, id: u8) -> bool {
    let mut x = col * TILE_SIZE;
    let mut y = row * TILE_SIZE;
    let mut r = x + TILE_SIZE;
    let mut b = y + TILE_SIZE;
    match id {
        3 | 5 | 9 | 13 | 14 | 17 | 18 | 21 | 22 | 43 | 45 => {
            x += THIN_TILE_SIZE;
            r -= THIN_TILE_SIZE;
        }
        4 | 6 | 15 | 16 | 19 | 20 | 23 | 24 | 44 | 46 => {
            y += THIN_TILE_SIZE;
            b -= THIN_TILE_SIZE;
        }
        _ => {}
    }
    rect_collide(p.global_ball_x, p.global_ball_y, p.global_ball_x + p.ball_size, p.global_ball_y + p.ball_size, x, y, r, b)
}

fn edge_collide(p: &Player, row: i32, col: i32, id: u8) -> bool {
    let mut x = col * TILE_SIZE;
    let mut y = row * TILE_SIZE;
    let mut r = x + TILE_SIZE;
    let mut b = y + TILE_SIZE;
    match id {
        13 | 17 => { x += 6; r -= 6; b -= 11; }
        14 | 18 | 22 | 26 => { x += 6; r -= 6; y += 11; }
        21 | 25 => { b = y; y -= 1; x += 6; r -= 6; }
        15 | 19 | 23 | 27 => { y += 6; b -= 6; r -= 11; }
        16 | 20 | 24 | 28 => { y += 6; b -= 6; x += 11; }
        _ => return false,
    }
    rect_collide(p.global_ball_x, p.global_ball_y, p.global_ball_x + p.ball_size, p.global_ball_y + p.ball_size, x, y, r, b)
}

fn free_at(p: &mut Player, lvl: &mut LevelData, x: i32, y: i32) -> bool {
    let mut none_hooks: Option<&mut dyn PhysicsHooks> = None;
    collision_detection(p, lvl, x, y, &mut none_hooks, true)
}

fn find_free_spot(p: &mut Player, lvl: &mut LevelData) -> bool {
    let gx = p.global_ball_x;
    let gy = p.global_ball_y;
    let xs = p.x_speed;
    let ys = p.y_speed;
    let rubber = p.cd_rubber_flag;
    let ramp = p.cd_ramp_flag;
    let found = walk_free_spot(p, lvl);
    p.global_ball_x = gx;
    p.global_ball_y = gy;
    p.x_speed = xs;
    p.y_speed = ys;
    p.cd_rubber_flag = rubber;
    p.cd_ramp_flag = ramp;
    found
}

fn walk_free_spot(p: &mut Player, lvl: &mut LevelData) -> bool {
    if free_at(p, lvl, p.x_pos, p.y_pos) {
        return true;
    }
    for offset in 1..=MAX_PLACEMENT_OFFSET {
        if free_at(p, lvl, p.x_pos, p.y_pos - offset) { p.y_pos -= offset; return true; }
        if free_at(p, lvl, p.x_pos - offset, p.y_pos - offset) { p.x_pos -= offset; p.y_pos -= offset; return true; }
        if free_at(p, lvl, p.x_pos + offset, p.y_pos - offset) { p.x_pos += offset; p.y_pos -= offset; return true; }
        if free_at(p, lvl, p.x_pos, p.y_pos + offset) { p.y_pos += offset; return true; }
        if free_at(p, lvl, p.x_pos - offset, p.y_pos + offset) { p.x_pos -= offset; p.y_pos += offset; return true; }
        if free_at(p, lvl, p.x_pos + offset, p.y_pos + offset) { p.x_pos += offset; p.y_pos += offset; return true; }
    }
    false
}

fn enlarge_ball(p: &mut Player, lvl: &mut LevelData) {
    if p.size_state == SizeState::Large {
        return;
    }
    p.size_state = SizeState::Large;
    p.ball_size = ENLARGED_SIZE;
    p.half_ball_size = HALF_ENLARGED_SIZE;
    if !find_free_spot(p, lvl) {
        shrink_ball(p);
    }
}

fn shrink_ball(p: &mut Player) {
    if p.size_state == SizeState::Small {
        return;
    }
    p.size_state = SizeState::Small;
    p.ball_size = NORMAL_SIZE;
    p.half_ball_size = HALF_NORMAL_SIZE;
}

pub fn pop_ball(p: &mut Player, hooks: &mut dyn PhysicsHooks) {
    if hooks.invincible() {
        return;
    }
    p.ball_state = BallState::Popped;
    p.pop_cntr = POPPED_FRAMES;
    hooks.on_pop(p.x_pos, p.y_pos);
    p.speed_bonus_cntr = 0;
    p.grav_bonus_cntr = 0;
    p.jump_bonus_cntr = 0;
    hooks.dec_life();
}

fn test_tile(
    p: &mut Player,
    lvl: &mut LevelData,
    ty: i32,
    tx: i32,
    mut can_move: bool,
    hooks: &mut Option<&mut dyn PhysicsHooks>,
    probe: bool,
) -> bool {
    if ty >= lvl.height || ty < 0 || tx >= lvl.width || tx < 0 {
        return false;
    }
    if p.ball_state == BallState::Popped {
        return false;
    }
    let tile = tile_raw_at(lvl, tx, ty);
    let id = tile & TILE_ID_MASK;
    if id >= TILE_DB_LEN {
        return can_move;
    }

    let mut probe_stub = ProbeHooks;
    let hooks_ref: Option<&mut dyn PhysicsHooks> = match hooks.as_deref_mut() {
        Some(h) => Some(h),
        None => if probe { Some(&mut probe_stub) } else { None },
    };

    if id == 1 {
        if square_collide(p, ty, tx) { can_move = false; } else { p.cd_ramp_flag = true; }
    } else if id == 2 {
        if square_collide(p, ty, tx) { p.cd_rubber_flag = true; can_move = false; } else { p.cd_ramp_flag = true; }
    } else if (3..=6).contains(&id) {
        if thin_collide(p, ty, tx, id) {
            can_move = false;
            if let Some(h) = hooks_ref {
                if !probe { pop_ball(p, h); }
            }
            return can_move;
        }
    } else if id == 10 {
        if let Some(idx) = find_moving_object_at(lvl, tx, ty) {
            let obj = &lvl.moving_objects[idx];
            let sx = obj.top_left[0] * TILE_SIZE + obj.offset[0];
            let sy = obj.top_left[1] * TILE_SIZE + obj.offset[1];
            if rect_collide(p.global_ball_x + 1, p.global_ball_y + 1, p.global_ball_x + p.ball_size - 1, p.global_ball_y + p.ball_size - 1, sx + 1, sy + 1, sx + 23, sy + 23) {
                can_move = false;
                if let Some(h) = hooks_ref {
                    if !probe { pop_ball(p, h); }
                }
                return can_move;
            }
        }
    } else if (13..=24).contains(&id) {
        if thin_collide(p, ty, tx, id) {
            let small = id <= 20;
            if small && p.size_state == SizeState::Large {
                can_move = false;
            } else if id == 14 || id == 18 || id == 22 {
                if id == 14 || id == 22 {
                    if let Some(h) = hooks_ref { h.ring_collected(lvl, tx, ty, id); }
                    return can_move;
                }
            } else {
                let edge = edge_collide(p, ty, tx, id);
                if edge { can_move = false; }
                if id == 23 {
                    if !edge {
                        if let Some(h) = hooks_ref { h.ring_collected(lvl, tx, ty, id); }
                        return can_move;
                    }
                } else if (13..=16).contains(&id) || (21..=24).contains(&id) {
                    if let Some(h) = hooks_ref { h.ring_collected(lvl, tx, ty, id); }
                    return can_move;
                }
            }
        }
    } else if id == 25 || id == 27 || id == 28 {
        if edge_collide(p, ty, tx, id) { can_move = false; }
    } else if (30..=37).contains(&id) {
        if triangle_collide(p, ty, tx, id) {
            can_move = false;
            p.cd_ramp_flag = true;
            if id >= 34 { p.cd_rubber_flag = true; }
        }
    }

    let Some(h) = hooks_ref else {
        return can_move;
    };

    match id {
        TILE_SPEED_BONUS => {
            can_move = false;
            if !probe {
                p.speed_bonus_cntr = BONUS_DURATION;
                h.on_pickup(p.x_pos, p.y_pos);
            }
        }
        TILE_DEFLATOR_FLOOR | TILE_DEFLATOR_LEFT_WALL | TILE_DEFLATOR_CEILING | TILE_DEFLATOR_RIGHT_WALL => {
            can_move = false;
            if !probe && p.ball_size == ENLARGED_SIZE {
                shrink_ball(p);
            }
        }
        TILE_INFLATOR_FLOOR | TILE_INFLATOR_LEFT_WALL | TILE_INFLATOR_CEILING | TILE_INFLATOR_RIGHT_WALL => {
            if thin_collide(p, ty, tx, id) {
                can_move = false;
                if !probe && p.ball_size == NORMAL_SIZE {
                    enlarge_ball(p, lvl);
                }
            }
        }
        TILE_CHECKPOINT => {
            if !probe {
                h.set_respawn(tx, ty, p.size_state);
            }
        }
        TILE_EXIT => {
            if thin_collide(p, ty, tx, id) {
                if !probe && h.exit_is_open() {
                    h.complete_level();
                } else {
                    can_move = false;
                }
            }
        }
        TILE_EXTRA_LIFE => {
            if !probe {
                h.extra_life(p.x_pos, p.y_pos);
                set_tile_id(lvl, tx, ty, 0);
            }
        }
        TILE_GRAVITY_FLOOR | TILE_GRAVITY_LEFT_WALL | TILE_GRAVITY_CEILING | TILE_GRAVITY_RIGHT_WALL => {
            can_move = false;
            if !probe {
                p.grav_bonus_cntr = BONUS_DURATION;
                h.on_pickup(p.x_pos, p.y_pos);
            }
        }
        TILE_JUMP_FLOOR | TILE_JUMP_LEFT_WALL | TILE_JUMP_CEILING | TILE_JUMP_RIGHT_WALL => {
            can_move = false;
            if !probe {
                p.jump_bonus_cntr = BONUS_DURATION;
                h.on_pickup(p.x_pos, p.y_pos);
            }
        }
        _ => {}
    }

    can_move
}

fn div_floor(a: i32, b: i32) -> i32 {
    a.div_euclid(b)
}

fn collision_detection(
    p: &mut Player,
    lvl: &mut LevelData,
    test_x: i32,
    test_y: i32,
    hooks: &mut Option<&mut dyn PhysicsHooks>,
    probe: bool,
) -> bool {
    let b = if test_y < 0 { 12 } else { 0 };
    let i = div_floor(test_x - p.half_ball_size, TILE_SIZE);
    let j = div_floor(test_y - b - p.half_ball_size, TILE_SIZE);
    p.global_ball_x = test_x - p.half_ball_size;
    p.global_ball_y = test_y - p.half_ball_size;
    let k = div_floor(test_x - 1 + p.half_ball_size, TILE_SIZE) + 1;
    let m = div_floor(test_y - b - 1 + p.half_ball_size, TILE_SIZE) + 1;
    let mut can_move = true;
    for n in i..k {
        for i1 in j..m {
            can_move = test_tile(p, lvl, i1, n, can_move, hooks, probe);
        }
    }
    can_move
}

fn is_at_ground(p: &mut Player, lvl: &mut LevelData, reverse: bool) -> bool {
    if p.grounded_flag {
        return true;
    }
    if if reverse { p.y_speed > 15 } else { p.y_speed < -15 } {
        if p.grounded_timer > 0 && if reverse { p.y_speed <= 25 } else { p.y_speed >= -25 } {
            return true;
        }
        return false;
    }
    if p.grounded_timer > 0 {
        return true;
    }
    let dy = if reverse { -2 } else { 2 };
    let gx = p.global_ball_x;
    let prev_gy = p.global_ball_y;
    let xs = p.x_speed;
    let ys = p.y_speed;
    let rubber = p.cd_rubber_flag;
    let ramp = p.cd_ramp_flag;
    let mut probe = ProbeHooks;
    let mut probe_opt: Option<&mut dyn PhysicsHooks> = Some(&mut probe);
    let blocked = !collision_detection(p, lvl, p.x_pos, p.y_pos + dy, &mut probe_opt, true);
    p.global_ball_x = gx;
    p.global_ball_y = prev_gy;
    p.x_speed = xs;
    p.y_speed = ys;
    p.cd_rubber_flag = rubber;
    p.cd_ramp_flag = ramp;
    blocked
}

pub fn player_update(p: &mut Player, lvl: &mut LevelData, hooks: &mut dyn PhysicsHooks) {
    p.prev_x = p.x_pos;
    p.prev_y = p.y_pos;
    if p.ball_state == BallState::Popped {
        p.pop_cntr -= 1;
        if p.pop_cntr <= 0 {
            p.ball_state = BallState::Dead;
        }
        return;
    }
    if p.global_ball_x == 0 && p.global_ball_y == 0 {
        p.global_ball_x = p.x_pos - p.half_ball_size;
        p.global_ball_y = p.y_pos - p.half_ball_size;
    }
    if p.grounded_timer > 0 {
        p.grounded_timer -= 1;
    }
    let ctx = div_floor(p.x_pos, TILE_SIZE);
    let cty = div_floor(p.y_pos, TILE_SIZE);
    if ctx >= 0 && ctx < lvl.width && cty >= 0 && cty < lvl.height {
        p.is_in_water = (tile_raw_at(lvl, ctx, cty) & TILE_FLAG_WATER) != 0;
    } else {
        p.is_in_water = false;
    }

    let (mut gravity, mut step) = if p.is_in_water {
        if p.ball_size == ENLARGED_SIZE {
            if p.grounded_flag {
                p.y_speed = -BASE_GRAVITY;
            }
            (UWATER_LARGE_MAX_GRAVITY, LARGE_UWATER_GRAVITY_ACCELL)
        } else {
            (UWATER_MAX_GRAVITY, UWATER_GRAVITY_ACCELL)
        }
    } else if p.ball_size == ENLARGED_SIZE {
        (LARGE_MAX_GRAVITY, LARGE_GRAVITY_ACCELL)
    } else {
        (NORMAL_MAX_GRAVITY, NORMAL_GRAVITY_ACCELL)
    };

    let mut reverse = false;
    if p.grav_bonus_cntr > 0 {
        reverse = true;
        gravity *= -1;
        step *= -1;
        p.grav_bonus_cntr -= 1;
        if p.grav_bonus_cntr == 0 {
            reverse = false;
            p.grounded_flag = false;
            gravity *= -1;
            step *= -1;
        }
    }
    if p.jump_bonus_cntr > 0 {
        if -p.jump_offset.abs() > JUMP_BONUS_STRENGTH {
            p.jump_offset = if reverse { -JUMP_BONUS_STRENGTH } else { JUMP_BONUS_STRENGTH };
        }
        p.jump_bonus_cntr -= 1;
    }
    p.slide_cntr += 1;
    if p.slide_cntr == 3 {
        p.slide_cntr = 0;
    }
    clamp_speed(p);
    if !p.is_in_water && !reverse && p.y_speed > 0 && p.y_speed < MIN_BOUNCE_SPEED {
        p.y_speed = MIN_BOUNCE_SPEED;
    }

    let y_iters = p.y_speed.abs() / MOVEMENT_STEP_DIVISOR;
    let mut slid_off_slope = false;
    let mut hooks_opt: Option<&mut dyn PhysicsHooks> = Some(hooks);
    for _ in 0..y_iters {
        let y_step = p.y_speed.signum();
        let probe_xs = p.x_speed;
        let probe_ys = p.y_speed;
        if collision_detection(p, lvl, p.x_pos, p.y_pos + y_step, &mut hooks_opt, false) {
            p.y_pos += y_step;
            p.grounded_flag = false;
            if gravity == -30 {
                let cur_ty = div_floor(p.y_pos, TILE_SIZE);
                if cur_ty >= 0 && cur_ty < lvl.height && ctx >= 0 && ctx < lvl.width {
                    if (tile_raw_at(lvl, ctx, cur_ty) & TILE_FLAG_WATER) == 0 {
                        p.y_speed >>= 1;
                        if (-MIN_BOUNCE_SPEED..=MIN_BOUNCE_SPEED).contains(&p.y_speed) {
                            p.y_speed = 0;
                        }
                    }
                }
            }
        } else {
            let falling_to_ground = y_step > 0 || (reverse && y_step < 0);
            if p.cd_ramp_flag && falling_to_ground {
                let mut probe = ProbeHooks;
                let mut probe_opt: Option<&mut dyn PhysicsHooks> = Some(&mut probe);
                for d in [1, 2, 3, 6] {
                    p.x_speed = probe_xs;
                    p.y_speed = probe_ys;
                    if collision_detection(p, lvl, p.x_pos + d, p.y_pos + y_step * d, &mut probe_opt, true) {
                        p.x_pos += d;
                        p.y_pos += y_step * d;
                        slid_off_slope = true;
                        break;
                    }
                    p.x_speed = probe_xs;
                    p.y_speed = probe_ys;
                    if collision_detection(p, lvl, p.x_pos - d, p.y_pos + y_step * d, &mut probe_opt, true) {
                        p.x_pos -= d;
                        p.y_pos += y_step * d;
                        slid_off_slope = true;
                        break;
                    }
                }
                p.x_speed = probe_xs;
                p.y_speed = probe_ys;
                if slid_off_slope {
                    p.cd_ramp_flag = false;
                    p.grounded_flag = false;
                    p.grounded_timer = 0;
                    break;
                }
            }
            if y_step > 0 || (reverse && y_step < 0) {
                p.y_speed = -p.y_speed / 2;
                p.grounded_flag = true;
                p.grounded_timer = 5;
                if p.cd_rubber_flag && (p.direction & MoveDir::UP) != 0 {
                    p.cd_rubber_flag = false;
                    p.jump_offset += if reverse { MIN_BOUNCE_SPEED } else { -MIN_BOUNCE_SPEED };
                } else if p.jump_bonus_cntr == 0 {
                    p.jump_offset = 0;
                }
                if p.y_speed > -MIN_BOUNCE_SPEED && p.y_speed < MIN_BOUNCE_SPEED {
                    p.y_speed = if reverse { -MIN_BOUNCE_SPEED } else { MIN_BOUNCE_SPEED };
                }
                break;
            }
            if y_step < 0 || (reverse && y_step > 0) {
                p.y_speed = if reverse { -ROOF_COLLISION_SPEED } else { -(p.y_speed >> 1) };
            }
        }
    }

    if slid_off_slope {
        let slope_step = (step.abs() / 3).max(1) * if step < 0 { -1 } else { 1 };
        if reverse {
            if p.y_speed > gravity {
                p.y_speed = (p.y_speed + slope_step).max(gravity);
            }
        } else if p.y_speed < gravity {
            p.y_speed = (p.y_speed + slope_step).min(gravity);
        }
    } else if reverse {
        if step == -2 && p.y_speed < gravity {
            p.y_speed = (p.y_speed + step).min(gravity);
        } else if !p.grounded_flag && p.y_speed > gravity {
            p.y_speed = (p.y_speed + step).max(gravity);
        }
    } else if step == -2 && p.y_speed > gravity {
        p.y_speed = (p.y_speed + step).max(gravity);
    } else if !p.grounded_flag && p.y_speed < gravity {
        p.y_speed = (p.y_speed + step).min(gravity);
    }

    let max_speed = if p.speed_bonus_cntr > 0 { MAX_HORZ_BONUS_SPEED } else { MAX_HORZ_SPEED };
    if p.speed_bonus_cntr > 0 {
        p.speed_bonus_cntr -= 1;
    }
    if p.ball_size == ENLARGED_SIZE && p.jump_bonus_cntr == 0 {
        p.jump_offset += if reverse { 5 } else { -5 };
    }
    if (p.direction & MoveDir::RIGHT) != 0 && p.x_speed < max_speed {
        p.x_speed += HORZ_ACCELL;
    } else if (p.direction & MoveDir::LEFT) != 0 && p.x_speed > -max_speed {
        p.x_speed -= HORZ_ACCELL;
    } else if p.x_speed > 0 {
        p.x_speed -= FRICTION_DECELL;
    } else if p.x_speed < 0 {
        p.x_speed += FRICTION_DECELL;
    }

    if is_at_ground(p, lvl, reverse) && (p.direction & MoveDir::UP) != 0 {
        p.y_speed = if reverse { -JUMP_STRENGTH + p.jump_offset } else { JUMP_STRENGTH + p.jump_offset };
        p.grounded_flag = false;
        p.grounded_timer = 0;
        p.direction &= !MoveDir::UP;
    }

    let x_iters = p.x_speed.abs() / MOVEMENT_STEP_DIVISOR;
    for _ in 0..x_iters {
        let x_step = p.x_speed.signum();
        let probe_xs = p.x_speed;
        let probe_ys = p.y_speed;
        if collision_detection(p, lvl, p.x_pos + x_step, p.y_pos, &mut hooks_opt, false) {
            p.x_pos += x_step;
        } else if p.cd_ramp_flag {
            p.cd_ramp_flag = false;
            p.x_speed = probe_xs;
            p.y_speed = probe_ys;
            let down_dir = if reverse { -1 } else { 1 };
            let mut diag_moved = false;
            let mut probe = ProbeHooks;
            let mut probe_opt: Option<&mut dyn PhysicsHooks> = Some(&mut probe);
            for d in [1, 2, 3, 6] {
                p.x_speed = probe_xs;
                p.y_speed = probe_ys;
                if collision_detection(p, lvl, p.x_pos + x_step, p.y_pos + down_dir * d, &mut probe_opt, true) {
                    p.x_pos += x_step;
                    p.y_pos += down_dir * d;
                    diag_moved = true;
                    break;
                }
                p.x_speed = probe_xs;
                p.y_speed = probe_ys;
                if collision_detection(p, lvl, p.x_pos + x_step, p.y_pos - down_dir * d, &mut probe_opt, true) {
                    p.x_pos += x_step;
                    p.y_pos -= down_dir * d;
                    diag_moved = true;
                    break;
                }
            }
            if diag_moved {
                p.x_speed = probe_xs;
                p.y_speed = probe_ys;
            } else {
                p.x_speed = -(probe_xs >> 1);
            }
        }
    }
}
