use super::constants::{MAX_LEVEL, TILE_FLAG_WATER, TILE_ID_MASK, TILE_SIZE};

const EMBEDDED_LEVELS: [&[u8]; MAX_LEVEL] = [
    include_bytes!("../../../public/levels/J2MElvl.001"),
    include_bytes!("../../../public/levels/J2MElvl.002"),
    include_bytes!("../../../public/levels/J2MElvl.003"),
    include_bytes!("../../../public/levels/J2MElvl.004"),
    include_bytes!("../../../public/levels/J2MElvl.005"),
    include_bytes!("../../../public/levels/J2MElvl.006"),
    include_bytes!("../../../public/levels/J2MElvl.007"),
    include_bytes!("../../../public/levels/J2MElvl.008"),
    include_bytes!("../../../public/levels/J2MElvl.009"),
    include_bytes!("../../../public/levels/J2MElvl.010"),
    include_bytes!("../../../public/levels/J2MElvl.011"),
];

#[derive(Clone, Debug)]
pub struct MovingObject {
    pub top_left: [i32; 2],
    pub bot_right: [i32; 2],
    pub direction: [i32; 2],
    pub offset: [i32; 2],
    pub prev_offset: [i32; 2],
}

#[derive(Clone, Debug)]
pub struct LevelData {
    pub width: i32,
    pub height: i32,
    pub start_pos_x: i32,
    pub start_pos_y: i32,
    pub start_tile_x: i32,
    pub start_tile_y: i32,
    pub ball_size: u8,
    pub exit_pos_x: i32,
    pub exit_pos_y: i32,
    pub total_rings: u32,
    pub tiles: Vec<u8>,
    pub moving_objects: Vec<MovingObject>,
}

pub fn parse_level(data: &[u8]) -> Option<LevelData> {
    if data.len() < 8 {
        return None;
    }
    let mut o = 0usize;
    let start_x = data[o] as i32;
    o += 1;
    let start_y = data[o] as i32;
    o += 1;
    let ball_size = data[o];
    o += 1;
    let exit_x = data[o] as i32;
    o += 1;
    let exit_y = data[o] as i32;
    o += 1;
    let total_rings = data[o] as u32;
    o += 1;
    let w = data[o] as i32;
    o += 1;
    let h = data[o] as i32;
    o += 1;
    if w <= 0 || h <= 0 || w > 255 || h > 255 {
        return None;
    }
    let grid_len = (w * h) as usize;
    if o + grid_len > data.len() {
        return None;
    }
    let tiles = data[o..o + grid_len].to_vec();
    o += grid_len;
    let half = if ball_size == 0 { 6 } else { 8 };
    let mut lvl = LevelData {
        width: w,
        height: h,
        start_pos_x: start_x * TILE_SIZE + half,
        start_pos_y: start_y * TILE_SIZE + half,
        start_tile_x: start_x,
        start_tile_y: start_y,
        ball_size,
        exit_pos_x: exit_x,
        exit_pos_y: exit_y,
        total_rings,
        tiles,
        moving_objects: Vec::new(),
    };
    if data.len() - o >= 1 {
        let n = data[o] as usize;
        o += 1;
        if n > 0 && n <= 16 && data.len() - o >= n * 8 {
            for _ in 0..n {
                let tlx = data[o] as i32;
                let tly = data[o + 1] as i32;
                let brx = data[o + 2] as i32;
                let bry = data[o + 3] as i32;
                let dx = (data[o + 4] as i8) as i32;
                let dy = (data[o + 5] as i8) as i32;
                let ox = data[o + 6] as i32;
                let oy = data[o + 7] as i32;
                o += 8;
                lvl.moving_objects.push(MovingObject {
                    top_left: [tlx, tly],
                    bot_right: [brx, bry],
                    direction: [dx, dy],
                    offset: [ox, oy],
                    prev_offset: [ox, oy],
                });
            }
        }
    }
    Some(lvl)
}

pub fn load_level(n: usize) -> Option<LevelData> {
    if n < 1 || n > MAX_LEVEL {
        return None;
    }
    parse_level(EMBEDDED_LEVELS[n - 1])
}

pub fn tile_raw_at(lvl: &LevelData, tx: i32, ty: i32) -> u8 {
    if tx < 0 || ty < 0 || tx >= lvl.width || ty >= lvl.height {
        return 1;
    }
    lvl.tiles[(ty * lvl.width + tx) as usize]
}

pub fn tile_id_at(lvl: &LevelData, tx: i32, ty: i32) -> u8 {
    tile_raw_at(lvl, tx, ty) & TILE_ID_MASK
}

pub fn set_tile_id(lvl: &mut LevelData, tx: i32, ty: i32, id: u8) {
    if tx < 0 || ty < 0 || tx >= lvl.width || ty >= lvl.height {
        return;
    }
    let idx = (ty * lvl.width + tx) as usize;
    let flags = lvl.tiles[idx] & !TILE_ID_MASK;
    lvl.tiles[idx] = flags | (id & TILE_ID_MASK);
}

pub fn is_water(lvl: &LevelData, tx: i32, ty: i32) -> bool {
    if tx < 0 || ty < 0 || tx >= lvl.width || ty >= lvl.height {
        return false;
    }
    (lvl.tiles[(ty * lvl.width + tx) as usize] & TILE_FLAG_WATER) != 0
}

pub fn update_moving_objects(lvl: &mut LevelData) {
    for obj in &mut lvl.moving_objects {
        obj.prev_offset = obj.offset;
        obj.offset[0] += obj.direction[0];
        let max_x = (obj.bot_right[0] - obj.top_left[0] - 2) * TILE_SIZE;
        let max_y = (obj.bot_right[1] - obj.top_left[1] - 2) * TILE_SIZE;
        if obj.offset[0] <= 0 {
            obj.offset[0] = 0;
            obj.direction[0] = -obj.direction[0];
        } else if obj.offset[0] >= max_x {
            obj.offset[0] = max_x;
            obj.direction[0] = -obj.direction[0];
        }
        obj.offset[1] += obj.direction[1];
        if obj.offset[1] <= 0 {
            obj.offset[1] = 0;
            obj.direction[1] = -obj.direction[1];
        } else if obj.offset[1] >= max_y {
            obj.offset[1] = max_y;
            obj.direction[1] = -obj.direction[1];
        }
    }
}

pub fn find_moving_object_at(lvl: &LevelData, tx: i32, ty: i32) -> Option<usize> {
    for (i, o) in lvl.moving_objects.iter().enumerate() {
        if o.top_left[0] <= tx && o.bot_right[0] > tx && o.top_left[1] <= ty && o.bot_right[1] > ty {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_11_levels_parse() {
        for n in 1..=MAX_LEVEL {
            let lvl = load_level(n).unwrap_or_else(|| panic!("level {n} failed to parse"));
            assert!(lvl.width > 0 && lvl.height > 0);
            assert_eq!(lvl.tiles.len(), (lvl.width * lvl.height) as usize);
        }
    }
}
