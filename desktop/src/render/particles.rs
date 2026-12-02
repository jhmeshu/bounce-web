use gpui::{Bounds, Hsla, PathBuilder, Rgba, Window, fill, point, px, size};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParticleKind {
    Sparkle,
    Bubble,
    Splash,
    Dust,
    Pop,
    Trail,
}

#[derive(Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub alpha: f32,
    pub life: f32,
    pub max_life: f32,
    pub scale: f32,
    pub color: u32,
    pub kind: ParticleKind,
}

pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    rng_state: u64,
}

impl ParticleSystem {
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(256),
            rng_state: 0x1234_5678_9abc_def0,
        }
    }

    pub fn rand_f32(&mut self) -> f32 {
        // xorshift64
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        ((x >> 40) as f32) / ((1u64 << 24) as f32)
    }

    pub fn emit_sparkles(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let angle = (std::f32::consts::TAU * i as f32) / count as f32 + (self.rand_f32() - 0.5) * 0.5;
            let speed = 1.0 + self.rand_f32() * 2.5;
            let max_life = 20.0 + self.rand_f32() * 15.0;
            let scale = 1.5 + self.rand_f32() * 1.5;
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 0.5,
                alpha: 1.0,
                life: 0.0,
                max_life,
                scale,
                color,
                kind: ParticleKind::Sparkle,
            });
        }
    }

    pub fn emit_pop(&mut self, x: f32, y: f32, count: usize) {
        for _ in 0..count {
            let angle = self.rand_f32() * std::f32::consts::TAU;
            let speed = 1.5 + self.rand_f32() * 3.5;
            let max_life = 25.0 + self.rand_f32() * 15.0;
            let scale = 2.0 + self.rand_f32() * 2.5;
            let color = if self.rand_f32() > 0.3 { 0xe33a3f } else { 0xffa07a };
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                alpha: 1.0,
                life: 0.0,
                max_life,
                scale,
                color,
                kind: ParticleKind::Pop,
            });
        }
    }

    pub fn emit_splash(&mut self, x: f32, y: f32, count: usize) {
        for _ in 0..count {
            let rx = (self.rand_f32() - 0.5) * 8.0;
            let vx = (self.rand_f32() - 0.5) * 2.2;
            let vy = -1.2 - self.rand_f32() * 2.5;
            let max_life = 18.0 + self.rand_f32() * 12.0;
            let scale = 1.0 + self.rand_f32() * 1.5;
            self.particles.push(Particle {
                x: x + rx,
                y,
                vx,
                vy,
                alpha: 0.9,
                life: 0.0,
                max_life,
                scale,
                color: 0x90e0ef,
                kind: ParticleKind::Splash,
            });
        }
    }

    pub fn emit_bounce_dust(&mut self, x: f32, y: f32, count: usize) {
        for _ in 0..count {
            let rx = (self.rand_f32() - 0.5) * 6.0;
            let vx = (self.rand_f32() - 0.5) * 1.8;
            let vy = -0.3 - self.rand_f32() * 0.8;
            let max_life = 15.0 + self.rand_f32() * 10.0;
            let scale = 1.5 + self.rand_f32() * 1.5;
            self.particles.push(Particle {
                x: x + rx,
                y,
                vx,
                vy,
                alpha: 0.6,
                life: 0.0,
                max_life,
                scale,
                color: 0xeadbb6,
                kind: ParticleKind::Dust,
            });
        }
    }

    pub fn emit_bubble(&mut self, x: f32, y: f32) {
        let rx = (self.rand_f32() - 0.5) * 6.0;
        let vx = (self.rand_f32() - 0.5) * 0.4;
        let vy = -0.6 - self.rand_f32() * 0.6;
        let max_life = 40.0 + self.rand_f32() * 30.0;
        let scale = 1.2 + self.rand_f32() * 1.8;
        self.particles.push(Particle {
            x: x + rx,
            y,
            vx,
            vy,
            alpha: 0.7,
            life: 0.0,
            max_life,
            scale,
            color: 0xcaf0f8,
            kind: ParticleKind::Bubble,
        });
    }

    pub fn emit_trail(&mut self, x: f32, y: f32, radius: f32, color: u32) {
        self.particles.push(Particle {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            alpha: 0.55,
            life: 0.0,
            max_life: 14.0,
            scale: radius,
            color,
            kind: ParticleKind::Trail,
        });
    }

    pub fn update(&mut self, dt_scale: f32) {
        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.life += dt_scale;
            if p.life >= p.max_life {
                self.particles.swap_remove(i);
                continue;
            }
            p.x += p.vx * dt_scale;
            p.y += p.vy * dt_scale;
            match p.kind {
                ParticleKind::Splash | ParticleKind::Pop => {
                    p.vy += 0.12 * dt_scale;
                }
                ParticleKind::Bubble => {
                    p.vx += (p.life * 0.2).sin() * 0.08 * dt_scale;
                }
                ParticleKind::Dust => {
                    let damp = 0.92_f32.powf(dt_scale);
                    p.vx *= damp;
                    p.vy *= damp;
                }
                _ => {}
            }
            p.alpha = (1.0 - p.life / p.max_life).max(0.0);
            i += 1;
        }
    }

    pub fn clear(&mut self) {
        self.particles.clear();
    }

    pub fn draw(&self, window: &mut Window, ox: f32, oy: f32, scale: f32) {
        for p in &self.particles {
            if p.alpha <= 0.01 {
                continue;
            }
            let sx = ox + p.x * scale;
            let sy = oy + p.y * scale;
            let col = rgba_alpha(p.color, p.alpha);
            match p.kind {
                ParticleKind::Sparkle => {
                    let s = p.scale * (1.0 - (p.life / p.max_life) * 0.5) * scale;
                    paint_rect(window, sx - s * 0.5, sy - s * 0.5, s, s, col);
                    let white = rgba_alpha(0xffffff, p.alpha * 0.9);
                    paint_rect(window, sx - s, sy - s * 0.2, s * 2.0, s * 0.4, white);
                    paint_rect(window, sx - s * 0.2, sy - s, s * 0.4, s * 2.0, white);
                }
                ParticleKind::Pop => {
                    let s = p.scale * (1.0 - (p.life / p.max_life) * 0.3) * scale;
                    paint_circle(window, sx, sy, s, col);
                }
                ParticleKind::Bubble => {
                    let s = p.scale * scale;
                    paint_circle(window, sx, sy, s, rgba_alpha(0xffffff, p.alpha * 0.25));
                    paint_circle(window, sx - s * 0.3, sy - s * 0.3, s * 0.25, rgba_alpha(0xffffff, p.alpha * 0.8));
                }
                ParticleKind::Splash | ParticleKind::Dust => {
                    paint_circle(window, sx, sy, p.scale * scale, col);
                }
                ParticleKind::Trail => {
                    let s = p.scale * (1.0 - (p.life / p.max_life) * 0.3) * scale;
                    paint_circle_stroke(window, sx, sy, s, 1.5 * scale, col);
                }
            }
        }
    }
}

fn rgba_alpha(hex: u32, alpha: f32) -> Hsla {
    let mut c: Rgba = gpui::rgb(hex);
    c.a = alpha.clamp(0.0, 1.0);
    c.into()
}

fn paint_rect(window: &mut Window, x: f32, y: f32, w: f32, h: f32, color: Hsla) {
    window.paint_quad(fill(
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        },
        color,
    ));
}

fn paint_circle(window: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut b = PathBuilder::fill();
    let steps = 12;
    for i in 0..steps {
        let a = (std::f32::consts::TAU * i as f32) / steps as f32;
        let pt = point(px(cx + a.cos() * r), px(cy + a.sin() * r));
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

fn paint_circle_stroke(window: &mut Window, cx: f32, cy: f32, r: f32, width: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(width.max(0.5)));
    let steps = 16;
    for i in 0..=steps {
        let a = (std::f32::consts::TAU * i as f32) / steps as f32;
        let pt = point(px(cx + a.cos() * r), px(cy + a.sin() * r));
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
