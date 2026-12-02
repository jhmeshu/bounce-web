use gpui::{Bounds, Hsla, PathBuilder, Rgba, Window, fill, point, px, size};

use crate::core::constants::{BallState, SizeState, TILE_SIZE};
use crate::core::game::{ExitState, Game};
use crate::core::level::{LevelData, tile_raw_at};

use super::particles::ParticleSystem;

pub struct WorldRenderState {
    pub smooth_cam_x: f32,
    pub smooth_cam_y: f32,
    pub cam_initialized: bool,
    pub screen_shake: f32,
    pub anim_time: f32,
    pub last_player_x: f32,
    pub ball_roll_angle: f32,
    pub was_in_water: bool,
    pub last_grounded: bool,
}

impl WorldRenderState {
    pub fn new() -> Self {
        Self {
            smooth_cam_x: 0.0,
            smooth_cam_y: 0.0,
            cam_initialized: false,
            screen_shake: 0.0,
            anim_time: 0.0,
            last_player_x: 0.0,
            ball_roll_angle: 0.0,
            was_in_water: false,
            last_grounded: false,
        }
    }
}

pub fn rgba(hex: u32, alpha: f32) -> Hsla {
    let mut c: Rgba = gpui::rgb(hex);
    c.a = alpha.clamp(0.0, 1.0);
    c.into()
}

pub fn rgb(hex: u32) -> Hsla {
    gpui::rgb(hex).into()
}

fn rect(window: &mut Window, ox: f32, oy: f32, s: f32, x: f32, y: f32, w: f32, h: f32, color: Hsla) {
    window.paint_quad(fill(
        Bounds {
            origin: point(px(ox + x * s), px(oy + y * s)),
            size: size(px(w * s), px(h * s)),
        },
        color,
    ));
}

fn rect_stroke(window: &mut Window, ox: f32, oy: f32, s: f32, x: f32, y: f32, w: f32, h: f32, sw: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px((sw * s).max(0.5)));
    let x0 = ox + x * s;
    let y0 = oy + y * s;
    let x1 = ox + (x + w) * s;
    let y1 = oy + (y + h) * s;
    b.move_to(point(px(x0), px(y0)));
    b.line_to(point(px(x1), px(y0)));
    b.line_to(point(px(x1), px(y1)));
    b.line_to(point(px(x0), px(y1)));
    b.line_to(point(px(x0), px(y0)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn line(window: &mut Window, ox: f32, oy: f32, s: f32, x0: f32, y0: f32, x1: f32, y1: f32, sw: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px((sw * s).max(0.5)));
    b.move_to(point(px(ox + x0 * s), px(oy + y0 * s)));
    b.line_to(point(px(ox + x1 * s), px(oy + y1 * s)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn poly(window: &mut Window, ox: f32, oy: f32, s: f32, pts: &[(f32, f32)], color: Hsla) {
    if pts.len() < 3 {
        return;
    }
    let mut b = PathBuilder::fill();
    for (i, &(x, y)) in pts.iter().enumerate() {
        let pt = point(px(ox + x * s), px(oy + y * s));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    b.close();
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn circle(window: &mut Window, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut b = PathBuilder::fill();
    let steps = if r * s > 10.0 { 20 } else { 12 };
    for i in 0..steps {
        let a = (std::f32::consts::TAU * i as f32) / steps as f32;
        let pt = point(px(ox + (cx + a.cos() * r) * s), px(oy + (cy + a.sin() * r) * s));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    b.close();
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn circle_stroke(window: &mut Window, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32, sw: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px((sw * s).max(0.5)));
    let steps = 20;
    for i in 0..=steps {
        let a = (std::f32::consts::TAU * i as f32) / steps as f32;
        let pt = point(px(ox + (cx + a.cos() * r) * s), px(oy + (cy + a.sin() * r) * s));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn ellipse_stroke(window: &mut Window, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, rx: f32, ry: f32, sw: f32, rot: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px((sw * s).max(0.5)));
    let steps = 20;
    let cr = rot.cos();
    let sr = rot.sin();
    for i in 0..=steps {
        let a = (std::f32::consts::TAU * i as f32) / steps as f32;
        let lx = a.cos() * rx;
        let ly = a.sin() * ry;
        let wx = cx + lx * cr - ly * sr;
        let wy = cy + lx * sr + ly * cr;
        let pt = point(px(ox + wx * s), px(oy + wy * s));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn ellipse_fill(window: &mut Window, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, rx: f32, ry: f32, color: Hsla) {
    let mut b = PathBuilder::fill();
    let steps = 16;
    for i in 0..steps {
        let a = (std::f32::consts::TAU * i as f32) / steps as f32;
        let pt = point(px(ox + (cx + a.cos() * rx) * s), px(oy + (cy + a.sin() * ry) * s));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    b.close();
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn elliptical_arc_stroke(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    a0: f32,
    a1: f32,
    sw: f32,
    color: Hsla,
) {
    let mut b = PathBuilder::stroke(px((sw * s).max(0.5)));
    let steps = 16;
    for i in 0..=steps {
        let a = a0 + (i as f32 / steps as f32) * (a1 - a0);
        let pt = point(px(ox + (cx + rx * a.cos()) * s), px(oy + (cy + ry * a.sin()) * s));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn draw_tile(window: &mut Window, ox: f32, oy: f32, s: f32, tx: i32, ty: i32, id: u8) {
    let x = (tx * TILE_SIZE) as f32;
    let y = (ty * TILE_SIZE) as f32;
    let ts = TILE_SIZE as f32;

    match id {
        1 => {
            // Red Brick
            rect(window, ox, oy, s, x - 0.5, y - 0.5, ts + 1.0, ts + 1.0, rgb(0xbf360c));
            poly(window, ox, oy, s, &[(x, y + ts), (x, y), (x + ts, y), (x + ts - 1.0, y + 1.0), (x + 1.0, y + 1.0), (x + 1.0, y + ts - 1.0)], rgb(0xff7043));
            poly(window, ox, oy, s, &[(x + ts, y), (x + ts, y + ts), (x, y + ts), (x + 1.0, y + ts - 1.0), (x + ts - 1.0, y + ts - 1.0), (x + ts - 1.0, y + 1.0)], rgb(0x5d1000));
            rect(window, ox, oy, s, x + 1.0, y + 5.0, ts - 2.0, 1.0, rgb(0x400c00));
            rect(window, ox, oy, s, x + 1.0, y + 6.0, ts - 2.0, 0.5, rgb(0xff8a65));
            rect(window, ox, oy, s, x + 5.0, y + 1.0, 1.0, 4.0, rgb(0x400c00));
            rect(window, ox, oy, s, x + 7.0, y + 6.5, 1.0, 4.5, rgb(0x400c00));
        }
        2 => {
            // Blue Rubber Bouncy Block
            rect(window, ox, oy, s, x - 0.5, y - 0.5, ts + 1.0, ts + 1.0, rgb(0x005bbb));
            rect(window, ox, oy, s, x + 1.0, y + 1.0, ts - 2.0, ts - 2.0, rgb(0x0088ff));
            rect(window, ox, oy, s, x + 2.0, y + 2.0, ts - 4.0, 3.0, rgba(0xcceeff, 0.8));
            circle(window, ox, oy, s, x + ts / 2.0, y + ts / 2.0 + 1.0, 2.0, rgba(0x00e5ff, 0.6));
            rect_stroke(window, ox, oy, s, x, y, ts, ts, 0.75, rgb(0x003388));
        }
        3 => {
            // Spike Up
            rect(window, ox, oy, s, x, y + ts - 2.0, ts, 2.0, rgb(0x4a1013));
            for i in 0..2 {
                let bx = x + (i as f32) * 6.0 + 1.0;
                poly(window, ox, oy, s, &[(bx, y + ts - 2.0), (bx + 2.5, y + 1.0), (bx + 2.5, y + ts - 2.0)], rgb(0xe0e0e0));
                poly(window, ox, oy, s, &[(bx + 2.5, y + 1.0), (bx + 5.0, y + ts - 2.0), (bx + 2.5, y + ts - 2.0)], rgb(0x757575));
                poly(window, ox, oy, s, &[(bx + 1.5, y + 4.0), (bx + 2.5, y + 1.0), (bx + 3.5, y + 4.0)], rgb(0xe53935));
            }
        }
        4 => {
            // Spike Left Wall (points right)
            rect(window, ox, oy, s, x, y, 2.0, ts, rgb(0x4a1013));
            for i in 0..2 {
                let by = y + (i as f32) * 6.0 + 1.0;
                poly(window, ox, oy, s, &[(x + 2.0, by), (x + ts - 1.0, by + 2.5), (x + 2.0, by + 2.5)], rgb(0xe0e0e0));
                poly(window, ox, oy, s, &[(x + ts - 1.0, by + 2.5), (x + 2.0, by + 5.0), (x + 2.0, by + 2.5)], rgb(0x757575));
                poly(window, ox, oy, s, &[(x + ts - 4.0, by + 1.5), (x + ts - 1.0, by + 2.5), (x + ts - 4.0, by + 3.5)], rgb(0xe53935));
            }
        }
        5 => {
            // Spike Down
            rect(window, ox, oy, s, x, y, ts, 2.0, rgb(0x4a1013));
            for i in 0..2 {
                let bx = x + (i as f32) * 6.0 + 1.0;
                poly(window, ox, oy, s, &[(bx, y + 2.0), (bx + 2.5, y + ts - 1.0), (bx + 2.5, y + 2.0)], rgb(0xe0e0e0));
                poly(window, ox, oy, s, &[(bx + 2.5, y + ts - 1.0), (bx + 5.0, y + 2.0), (bx + 2.5, y + 2.0)], rgb(0x757575));
                poly(window, ox, oy, s, &[(bx + 1.5, y + ts - 4.0), (bx + 2.5, y + ts - 1.0), (bx + 3.5, y + ts - 4.0)], rgb(0xe53935));
            }
        }
        6 => {
            // Spike Right Wall (points left)
            rect(window, ox, oy, s, x + ts - 2.0, y, 2.0, ts, rgb(0x4a1013));
            for i in 0..2 {
                let by = y + (i as f32) * 6.0 + 1.0;
                poly(window, ox, oy, s, &[(x + ts - 2.0, by), (x + 1.0, by + 2.5), (x + ts - 2.0, by + 2.5)], rgb(0xe0e0e0));
                poly(window, ox, oy, s, &[(x + 1.0, by + 2.5), (x + ts - 2.0, by + 5.0), (x + ts - 2.0, by + 2.5)], rgb(0x757575));
                poly(window, ox, oy, s, &[(x + 4.0, by + 1.5), (x + 1.0, by + 2.5), (x + 4.0, by + 3.5)], rgb(0xe53935));
            }
        }
        7 => {
            // Checkpoint Gem Off
            rect(window, ox, oy, s, x + 3.0, y + ts - 2.0, 6.0, 2.0, rgb(0x555555));
            poly(window, ox, oy, s, &[(x + 6.0, y + 1.0), (x + 10.0, y + 5.0), (x + 6.0, y + 10.0), (x + 2.0, y + 5.0)], rgb(0xf57c00));
            poly(window, ox, oy, s, &[(x + 6.0, y + 1.0), (x + 10.0, y + 5.0), (x + 6.0, y + 5.0)], rgb(0xffb74d));
            poly(window, ox, oy, s, &[(x + 6.0, y + 1.0), (x + 2.0, y + 5.0), (x + 6.0, y + 5.0)], rgb(0xffe082));
            poly(window, ox, oy, s, &[(x + 6.0, y + 5.0), (x + 6.0, y + 10.0), (x + 10.0, y + 5.0)], rgb(0xe65100));
            circle(window, ox, oy, s, x + 5.0, y + 4.0, 1.0, rgba(0xffffff, 0.9));
        }
        8 => {
            // Checkpoint Gem On
            rect(window, ox, oy, s, x + 3.0, y + ts - 2.0, 6.0, 2.0, rgb(0x1b5e20));
            circle(window, ox, oy, s, x + 6.0, y + 5.0, 5.5, rgba(0x00e676, 0.35));
            poly(window, ox, oy, s, &[(x + 6.0, y + 1.0), (x + 10.0, y + 5.0), (x + 6.0, y + 10.0), (x + 2.0, y + 5.0)], rgb(0x00c853));
            poly(window, ox, oy, s, &[(x + 6.0, y + 1.0), (x + 10.0, y + 5.0), (x + 6.0, y + 5.0)], rgb(0x69f0ae));
            poly(window, ox, oy, s, &[(x + 6.0, y + 1.0), (x + 2.0, y + 5.0), (x + 6.0, y + 5.0)], rgb(0xb9f6ca));
            poly(window, ox, oy, s, &[(x + 6.0, y + 5.0), (x + 6.0, y + 10.0), (x + 10.0, y + 5.0)], rgb(0x007e33));
            circle(window, ox, oy, s, x + 5.0, y + 4.0, 1.5, rgb(0xffffff));
        }
        13..=28 => {
            let active = (13..=16).contains(&id) || (21..=24).contains(&id);
            let is_large = id >= 21;
            let vert = (id - 13) % 4 < 2;
            let is_top_or_left = (id - 13) % 2 == 0;
            let main_col = rgb(if active { if is_large { 0xffb300 } else { 0xffc107 } } else { 0xb0bec5 });
            let light_col = rgb(if active { if is_large { 0xfff59d } else { 0xfff9c4 } } else { 0xeceff1 });
            let dark_col = rgb(if active { if is_large { 0xff6f00 } else { 0xff8f00 } } else { 0x78909c });
            let mount_col = rgb(0x37474f);
            let mount_hi = rgb(0x546e7a);
            let r_major = if is_large { 10.2 } else { 7.5 };
            let r_minor = if is_large { 4.6 } else { 3.4 };
            let stroke_w = if is_large { 2.0 } else { 1.6 };
            let hi_w = if is_large { 0.8 } else { 0.6 };

            if vert {
                let (a0, a1, cy) = if is_top_or_left {
                    (std::f32::consts::PI, std::f32::consts::TAU, y + ts)
                } else {
                    (0.0, std::f32::consts::PI, y)
                };
                elliptical_arc_stroke(window, ox, oy, s, x + 6.0, cy, r_minor, r_major, a0, a1, stroke_w + 0.6, dark_col);
                elliptical_arc_stroke(window, ox, oy, s, x + 6.0, cy, r_minor, r_major, a0, a1, stroke_w, main_col);
                let h_off = if is_top_or_left { 0.3 } else { -0.3 };
                elliptical_arc_stroke(window, ox, oy, s, x + 6.0, cy, r_minor - 0.2, r_major + h_off, a0, a1, hi_w, light_col);
                if is_top_or_left {
                    let apex_y = ts - r_major;
                    rect(window, ox, oy, s, x + 5.0, y, 2.0, apex_y + 0.5, mount_col);
                    circle(window, ox, oy, s, x + 6.0, y + apex_y, 1.1, mount_hi);
                } else {
                    let base_y = r_major;
                    rect(window, ox, oy, s, x + 4.5, y + base_y - 0.5, 3.0, ts - base_y + 0.5, mount_col);
                    rect(window, ox, oy, s, x + 4.0, y + ts - 1.5, 4.0, 1.5, mount_hi);
                }
            } else {
                let (a0, a1, cx) = if is_top_or_left {
                    (0.5 * std::f32::consts::PI, 1.5 * std::f32::consts::PI, x + ts)
                } else {
                    (1.5 * std::f32::consts::PI, 2.5 * std::f32::consts::PI, x)
                };
                elliptical_arc_stroke(window, ox, oy, s, cx, y + 6.0, r_major, r_minor, a0, a1, stroke_w + 0.6, dark_col);
                elliptical_arc_stroke(window, ox, oy, s, cx, y + 6.0, r_major, r_minor, a0, a1, stroke_w, main_col);
                let h_off = if is_top_or_left { 0.3 } else { -0.3 };
                elliptical_arc_stroke(window, ox, oy, s, cx, y + 6.0, r_major + h_off, r_minor - 0.2, a0, a1, hi_w, light_col);
                if is_top_or_left {
                    let edge_x = ts - r_major;
                    rect(window, ox, oy, s, x, y + 5.0, edge_x + 0.5, 2.0, mount_col);
                    rect(window, ox, oy, s, x, y + 4.5, 1.6, 3.0, mount_hi);
                } else {
                    let edge_x = r_major;
                    rect(window, ox, oy, s, x + edge_x - 0.5, y + 5.0, ts - edge_x + 0.5, 2.0, mount_col);
                    rect(window, ox, oy, s, x + ts - 1.6, y + 4.5, 1.6, 3.0, mount_hi);
                }
            }
        }
        29 => {
            // Extra Life
            circle(window, ox, oy, s, x + 6.0, y + 6.0, 5.5, rgba(0xffd54f, 0.3));
            circle(window, ox, oy, s, x + 6.0, y + 6.0, 4.2, rgb(0xffa000));
            circle(window, ox, oy, s, x + 5.0, y + 5.0, 3.2, rgb(0xffd54f));
            circle(window, ox, oy, s, x + 4.5, y + 4.5, 1.5, rgb(0xffffff));
            poly(
                window, ox, oy, s,
                &[
                    (x + 6.0, y + 3.0), (x + 7.0, y + 5.0), (x + 9.0, y + 5.0),
                    (x + 7.5, y + 6.5), (x + 8.0, y + 8.5), (x + 6.0, y + 7.2),
                    (x + 4.0, y + 8.5), (x + 4.5, y + 6.5), (x + 3.0, y + 5.0), (x + 5.0, y + 5.0),
                ],
                rgb(0xff6f00),
            );
        }
        30 => {
            poly(window, ox, oy, s, &[(x, y), (x + ts, y), (x, y + ts)], rgb(0xbf360c));
            line(window, ox, oy, s, x + ts, y, x, y + ts, 1.2, rgb(0xff8a65));
        }
        31 => {
            poly(window, ox, oy, s, &[(x, y), (x + ts, y), (x + ts, y + ts)], rgb(0xbf360c));
            line(window, ox, oy, s, x, y, x + ts, y + ts, 1.2, rgb(0xff8a65));
        }
        32 => {
            poly(window, ox, oy, s, &[(x + ts, y), (x + ts, y + ts), (x, y + ts)], rgb(0xbf360c));
            line(window, ox, oy, s, x + ts, y, x, y + ts, 1.2, rgb(0xff8a65));
        }
        33 => {
            poly(window, ox, oy, s, &[(x, y), (x + ts, y + ts), (x, y + ts)], rgb(0xbf360c));
            line(window, ox, oy, s, x, y, x + ts, y + ts, 1.2, rgb(0xff8a65));
        }
        34 => {
            poly(window, ox, oy, s, &[(x, y), (x + ts, y), (x, y + ts)], rgb(0x005bbb));
            line(window, ox, oy, s, x + ts, y, x, y + ts, 1.5, rgb(0x00e5ff));
        }
        35 => {
            poly(window, ox, oy, s, &[(x, y), (x + ts, y), (x + ts, y + ts)], rgb(0x005bbb));
            line(window, ox, oy, s, x, y, x + ts, y + ts, 1.5, rgb(0x00e5ff));
        }
        36 => {
            poly(window, ox, oy, s, &[(x + ts, y), (x + ts, y + ts), (x, y + ts)], rgb(0x005bbb));
            line(window, ox, oy, s, x + ts, y, x, y + ts, 1.5, rgb(0x00e5ff));
        }
        37 => {
            poly(window, ox, oy, s, &[(x, y), (x + ts, y + ts), (x, y + ts)], rgb(0x005bbb));
            line(window, ox, oy, s, x, y, x + ts, y + ts, 1.5, rgb(0x00e5ff));
        }
        38 => {
            // Speed Bonus
            rect(window, ox, oy, s, x + 1.0, y + 1.0, ts - 2.0, ts - 2.0, rgb(0x212121));
            rect_stroke(window, ox, oy, s, x + 1.0, y + 1.0, ts - 2.0, ts - 2.0, 0.8, rgb(0xffd54f));
            poly(window, ox, oy, s, &[(x + 3.0, y + 3.0), (x + 6.0, y + 6.0), (x + 3.0, y + 9.0), (x + 4.5, y + 9.0), (x + 7.5, y + 6.0), (x + 4.5, y + 3.0)], rgb(0xffd54f));
            poly(window, ox, oy, s, &[(x + 6.0, y + 3.0), (x + 9.0, y + 6.0), (x + 6.0, y + 9.0), (x + 7.5, y + 9.0), (x + 10.5, y + 6.0), (x + 7.5, y + 3.0)], rgb(0xffea00));
        }
        39..=42 => {
            // Deflator purple flower
            draw_flower(window, ox, oy, s, x, y, 0x7b1fa2, 0xce93d8, 0x4a148c);
        }
        43..=46 => {
            // Inflator green flower
            draw_flower(window, ox, oy, s, x, y, 0x1b5e20, 0x81c784, 0x00e676);
        }
        47..=50 => {
            // Gravity pad
            rect(window, ox, oy, s, x - 0.5, y - 0.5, ts + 1.0, ts + 1.0, rgb(0x0d47a1));
            rect_stroke(window, ox, oy, s, x + 1.0, y + 1.0, ts - 2.0, ts - 2.0, 0.75, rgb(0x82b1ff));
            circle_stroke(window, ox, oy, s, x + 6.0, y + 6.0, 4.2, 0.8, rgb(0x448aff));
            circle_stroke(window, ox, oy, s, x + 6.0, y + 6.0, 2.2, 0.8, rgb(0x2979ff));
            circle(window, ox, oy, s, x + 6.0, y + 6.0, 1.0, rgb(0xffffff));
        }
        51..=54 => {
            // Jump pad
            rect(window, ox, oy, s, x - 0.5, y - 0.5, ts + 1.0, ts + 1.0, rgb(0xe65100));
            rect_stroke(window, ox, oy, s, x + 1.0, y + 1.0, ts - 2.0, ts - 2.0, 0.75, rgb(0xffd180));
            poly(
                window, ox, oy, s,
                &[
                    (x + 6.0, y + 2.0), (x + 3.0, y + 5.0), (x + 5.0, y + 5.0),
                    (x + 5.0, y + 9.0), (x + 7.0, y + 9.0), (x + 7.0, y + 5.0), (x + 9.0, y + 5.0),
                ],
                rgb(0xffab00),
            );
            rect(window, ox, oy, s, x + 3.0, y + 9.5, 6.0, 1.5, rgb(0xff6d00));
        }
        _ => {}
    }
}

fn draw_flower(window: &mut Window, ox: f32, oy: f32, s: f32, x: f32, y: f32, petal: u32, petal_light: u32, center: u32) {
    circle(window, ox, oy, s, x + 6.0, y + 6.0, 5.7, rgba(0xffffff, 0.16));
    for i in 0..6 {
        let a = (std::f32::consts::PI / 3.0) * i as f32 - std::f32::consts::FRAC_PI_2;
        let px = x + 6.0 + a.cos() * 3.3;
        let py = y + 6.0 + a.sin() * 3.3;
        circle(window, ox, oy, s, px, py, 2.05, rgb(petal));
        circle(window, ox, oy, s, px - 0.55, py - 0.55, 0.95, rgba(petal_light, 0.9));
    }
    circle(window, ox, oy, s, x + 6.0, y + 6.0, 1.6, rgb(center));
    circle(window, ox, oy, s, x + 5.5, y + 5.5, 0.55, rgba(0xffffff, 0.95));
}

fn draw_exit(window: &mut Window, ox: f32, oy: f32, s: f32, game: &Game, lvl: &LevelData, anim_time: f32) {
    let ex = (lvl.exit_pos_x * TILE_SIZE) as f32;
    let ey = (lvl.exit_pos_y * TILE_SIZE) as f32;
    let is_open = game.exit_state == ExitState::Open || game.exit_offset > 0;
    let off = game.exit_offset as f32;

    rect(window, ox, oy, s, ex, ey, 24.0, 24.0, rgb(0x1a1a2e));

    if is_open {
        let pulse = ((anim_time * 4.0).sin() + 1.0) * 0.5;
        circle(window, ox, oy, s, ex + 12.0, ey + 12.0, 9.0, rgba(0x00e5ff, 0.3 + pulse * 0.3));
        circle(window, ox, oy, s, ex + 12.0, ey + 12.0, 6.0, rgba(0x7c4dff, 0.5));
        circle(window, ox, oy, s, ex + 12.0, ey + 12.0, 3.0, rgb(0xffffff));
        for i in 0..4 {
            let a = anim_time * 2.0 + std::f32::consts::FRAC_PI_2 * i as f32;
            line(window, ox, oy, s, ex + 12.0, ey + 12.0, ex + 12.0 + a.cos() * 9.0, ey + 12.0 + a.sin() * 9.0, 1.2, rgba(0x00e5ff, 0.7));
        }
    } else {
        rect(window, ox, oy, s, ex + 4.0, ey + 4.0, 16.0, 16.0, rgb(0x2d1217));
        circle(window, ox, oy, s, ex + 12.0, ey + 12.0, 4.0, rgb(0xe53935));
    }

    let door_h = (24.0 - off).max(0.0);
    if door_h > 0.0 {
        rect(window, ox, oy, s, ex + 2.0, ey + off, 20.0, door_h, rgb(0x37474f));
        if door_h > 4.0 {
            rect(window, ox, oy, s, ex + 4.0, ey + off + 2.0, 16.0, door_h - 4.0, rgb(0xfbc02d));
        }
        if door_h > 8.0 {
            rect(window, ox, oy, s, ex + 6.0, ey + off + 4.0, 12.0, door_h - 8.0, rgb(0x212121));
        }
        if door_h > 12.0 {
            rect(window, ox, oy, s, ex + 8.0, ey + off + 6.0, 8.0, door_h - 12.0, rgb(0xe53935));
        }
    }

    rect(window, ox, oy, s, ex, ey, 3.0, 24.0, rgb(0x263238));
    rect(window, ox, oy, s, ex + 21.0, ey, 3.0, 24.0, rgb(0x263238));
    rect(window, ox, oy, s, ex, ey, 24.0, 3.0, rgb(0x37474f));
    rect(window, ox, oy, s, ex, ey + 21.0, 24.0, 3.0, rgb(0x37474f));

    let led_col = rgb(if is_open { 0x00e676 } else { 0xff1744 });
    circle(window, ox, oy, s, ex + 2.0, ey + 2.0, 1.2, led_col);
    circle(window, ox, oy, s, ex + 22.0, ey + 2.0, 1.2, led_col);
    circle(window, ox, oy, s, ex + 2.0, ey + 22.0, 1.2, led_col);
    circle(window, ox, oy, s, ex + 22.0, ey + 22.0, 1.2, led_col);
}

fn draw_moving_spikes(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    lvl: &LevelData,
    cam_x: f32,
    cam_y: f32,
    view_w: f32,
    view_h: f32,
    alpha: f32,
    anim_time: f32,
) {
    for o in &lvl.moving_objects {
        let sx = (o.top_left[0] * 12) as f32 + o.prev_offset[0] as f32 + (o.offset[0] - o.prev_offset[0]) as f32 * alpha;
        let sy = (o.top_left[1] * 12) as f32 + o.prev_offset[1] as f32 + (o.offset[1] - o.prev_offset[1]) as f32 * alpha;
        let cx = sx + 12.0;
        let cy = sy + 12.0;

        if cx < cam_x - 36.0 || cx > cam_x + view_w + 36.0 || cy < cam_y - 36.0 || cy > cam_y + view_h + 36.0 {
            continue;
        }

        let half = 12.0;
        rect(window, ox, oy, s, cx - half, cy - half, half * 2.0, half * 2.0, rgb(0x212121));
        rect_stroke(window, ox, oy, s, cx - half + 1.5, cy - half + 1.5, (half - 1.5) * 2.0, (half - 1.5) * 2.0, 1.2, rgb(0xd32f2f));

        let pulse = ((anim_time * 8.0).sin() + 1.0) * 0.5;
        circle(window, ox, oy, s, cx, cy, 4.0, rgba(0xff1744, 0.7 + pulse * 0.3));
        circle(window, ox, oy, s, cx, cy, 1.5, rgb(0xffffff));

        for i in 0..8 {
            let a = std::f32::consts::FRAC_PI_4 * i as f32;
            let ca = a.cos();
            let sa = a.sin();
            let rb = half / ca.abs().max(sa.abs());
            let rt = (rb + if i % 2 == 0 { 3.5 } else { 0.8 }).min(16.0);
            let bx = cx + ca * rb;
            let by = cy + sa * rb;
            let tip_x = cx + ca * rt;
            let tip_y = cy + sa * rt;
            let p1x = bx - sa * 2.0;
            let p1y = by + ca * 2.0;
            let p2x = bx + sa * 2.0;
            let p2y = by - ca * 2.0;
            poly(window, ox, oy, s, &[(p1x, p1y), (tip_x, tip_y), (p2x, p2y)], rgb(0xeeeeee));
            poly(window, ox, oy, s, &[(p1x, p1y), (tip_x, tip_y), (bx, by)], rgb(0xbdbdbd));
        }
    }
}

fn draw_water(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    lvl: &LevelData,
    min_tx: i32,
    max_tx: i32,
    min_ty: i32,
    max_ty: i32,
    anim_time: f32,
    particles: &mut ParticleSystem,
) {
    let t = anim_time * 4.0;
    let over = 1.0;
    let top_lift = 2.0;
    let ts = TILE_SIZE as f32;

    for y in min_ty..max_ty {
        for x in min_tx..max_tx {
            let raw = tile_raw_at(lvl, x, y);
            if (raw & 0x40) == 0 {
                continue;
            }
            let wx = (x * TILE_SIZE) as f32;
            let wy = (y * TILE_SIZE) as f32;
            let above_raw = if y == 0 { 0 } else { tile_raw_at(lvl, x, y - 1) };
            let is_surface = (above_raw & 0x40) == 0;

            if is_surface {
                let x0 = wx - over;
                let x1 = wx + ts + over;
                let wave_y0 = ((x0 + t * 4.0) * 0.35).sin() * 1.6;
                let wave_y1 = ((x1 + t * 4.0) * 0.35).sin() * 1.6;
                poly(
                    window, ox, oy, s,
                    &[
                        (x0, wy + wave_y0 - top_lift),
                        (x1, wy + wave_y1 - top_lift),
                        (x1, wy + ts + over),
                        (x0, wy + ts + over),
                    ],
                    rgba(0x0277bd, 0.72),
                );
                let crest_y0 = ((wx + t * 4.0) * 0.35).sin() * 1.6;
                let crest_y1 = ((wx + ts + t * 4.0) * 0.35).sin() * 1.6;
                line(window, ox, oy, s, wx, wy + crest_y0 - top_lift, wx + ts, wy + crest_y1 - top_lift, 1.2, rgba(0xb3e5fc, 0.85));

                if (raw & 0x3f) == 0 && particles.rand_f32() < 0.02 {
                    let rx = particles.rand_f32() * 12.0;
                    particles.emit_bubble(wx + rx, wy + 8.0);
                }
            } else {
                rect(window, ox, oy, s, wx - over, wy - over, ts + over * 2.0, ts + over * 2.0, rgba(0x01579b, 0.72));
            }
        }
    }
}

pub fn render_world(
    window: &mut Window,
    bounds: Bounds<gpui::Pixels>,
    game: &Game,
    state: &mut WorldRenderState,
    particles: &mut ParticleSystem,
    interp_alpha: f32,
    delta_ms: f32,
) {
    let Some(lvl) = &game.level else {
        return;
    };

    let dt_scale = (delta_ms / 33.333).clamp(0.0, 3.0);
    state.anim_time += 0.03 * dt_scale;

    if !state.cam_initialized || game.cam_snap {
        state.smooth_cam_x = game.cam_x as f32;
        state.smooth_cam_y = game.cam_y as f32;
        state.cam_initialized = true;
    } else {
        let cam_k = 1.0 - (1.0_f32 - 0.22).powf((delta_ms / 16.667).clamp(0.0, 3.5));
        state.smooth_cam_x += (game.cam_x as f32 - state.smooth_cam_x) * cam_k;
        state.smooth_cam_y += (game.cam_y as f32 - state.smooth_cam_y) * cam_k;
    }

    let mut shake_x = 0.0;
    let mut shake_y = 0.0;
    if state.screen_shake > 0.1 {
        shake_x = (particles.rand_f32() - 0.5) * state.screen_shake;
        shake_y = (particles.rand_f32() - 0.5) * state.screen_shake;
        state.screen_shake *= 0.86_f32.powf(dt_scale);
    }

    let rw: f32 = bounds.size.width.into();
    let rh: f32 = bounds.size.height.into();
    let view_w = 480.0_f32;
    let view_h = 272.0_f32;
    let s = (rw / view_w).min(rh / view_h).max(0.5);
    let offset_x = (rw - view_w * s) * 0.5;
    let offset_y = (rh - view_h * s) * 0.5;

    let ox = offset_x + (-state.smooth_cam_x + shake_x) * s;
    let oy = offset_y + (-state.smooth_cam_y + shake_y) * s;

    // Background
    window.paint_quad(fill(bounds, rgb(0xe3d3a2)));

    let min_tx = ((state.smooth_cam_x - 24.0) / TILE_SIZE as f32).floor().max(0.0) as i32;
    let max_tx = ((state.smooth_cam_x + view_w + 24.0) / TILE_SIZE as f32).ceil().min(lvl.width as f32) as i32;
    let min_ty = ((state.smooth_cam_y - 24.0) / TILE_SIZE as f32).floor().max(0.0) as i32;
    let max_ty = ((state.smooth_cam_y + view_h + 24.0) / TILE_SIZE as f32).ceil().min(lvl.height as f32) as i32;

    // Static + dynamic tiles
    for y in min_ty..max_ty {
        for x in min_tx..max_tx {
            let id = tile_raw_at(lvl, x, y) & 0x3f;
            if id != 0 && id != 9 && id != 10 {
                draw_tile(window, ox, oy, s, x, y, id);
            }
        }
    }

    draw_exit(window, ox, oy, s, game, lvl, state.anim_time);
    draw_moving_spikes(window, ox, oy, s, lvl, state.smooth_cam_x, state.smooth_cam_y, view_w, view_h, interp_alpha, state.anim_time);
    draw_water(window, ox, oy, s, lvl, min_tx, max_tx, min_ty, max_ty, state.anim_time, particles);

    // Ball
    let p = &game.player;
    let r = if p.size_state == SizeState::Large { 8.0 } else { 6.0 };
    let bx = p.prev_x as f32 + (p.x_pos - p.prev_x) as f32 * interp_alpha;
    let by = p.prev_y as f32 + (p.y_pos - p.prev_y) as f32 * interp_alpha;

    if p.is_in_water != state.was_in_water {
        particles.emit_splash(bx, by, 10);
        state.was_in_water = p.is_in_water;
    }
    if p.grounded_flag && !state.last_grounded && p.y_speed.abs() > 10 {
        particles.emit_bounce_dust(bx, by + r, 6);
    }
    state.last_grounded = p.grounded_flag;

    let dx = bx - state.last_player_x;
    if dx.abs() > 0.01 && dx.abs() < 15.0 {
        state.ball_roll_angle += dx / r;
    }
    state.last_player_x = bx;

    if p.ball_state == BallState::Popped {
        circle(window, ox, oy, s, bx, by, r * 0.9, rgb(0x616161));
        circle(window, ox, oy, s, bx - 2.0, by - 2.0, r * 0.35, rgb(0x9e9e9e));
    } else {
        // Drop shadow
        ellipse_fill(window, ox, oy, s, bx, by + r + 1.5, r * 0.85, r * 0.3, rgba(0x000000, if p.grounded_flag { 0.35 } else { 0.18 }));
        // 3D Spherical shading
        circle(window, ox, oy, s, bx, by, r, rgb(0x8a0b12));
        circle(window, ox, oy, s, bx - r * 0.15, by - r * 0.15, r * 0.9, rgb(0xd32f2f));
        circle(window, ox, oy, s, bx - r * 0.3, by - r * 0.3, r * 0.65, rgb(0xf44336));
        circle(window, ox, oy, s, bx - r * 0.42, by - r * 0.42, r * 0.28, rgba(0xffffff, 0.92));
        ellipse_stroke(window, ox, oy, s, bx, by, r * 0.95, r * 0.28, 0.9, state.ball_roll_angle, rgba(0xffffff, 0.35));
        circle_stroke(window, ox, oy, s, bx, by, r, 0.75, rgb(0x4a0508));

        if p.speed_bonus_cntr > 0 {
            circle_stroke(window, ox, oy, s, bx, by, r + 2.5, 1.4, rgba(0xffeb3b, 0.8));
            if particles.rand_f32() < 0.35 {
                particles.emit_trail(bx, by, r * 0.85, 0xffd54f);
            }
        }
        if p.grav_bonus_cntr > 0 {
            let pulse = ((state.anim_time * 6.0).sin() + 1.0) * 1.5;
            circle_stroke(window, ox, oy, s, bx, by, r + 2.0 + pulse, 1.2, rgba(0x00e5ff, 0.75));
        }
        if p.jump_bonus_cntr > 0 {
            circle_stroke(window, ox, oy, s, bx, by, r + 2.0, 1.4, rgba(0xff6d00, 0.85));
            poly(window, ox, oy, s, &[(bx - 2.0, by - r - 2.0), (bx, by - r - 5.0), (bx + 2.0, by - r - 2.0)], rgb(0xffd54f));
        }
        if game.invincible {
            circle_stroke(window, ox, oy, s, bx, by, r + 3.0, 1.8, rgb(0x00e5ff));
        }
    }

    particles.update(dt_scale);
    particles.draw(window, ox, oy, s);
}
