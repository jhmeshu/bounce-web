#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod render;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, AppContext, Application, Bounds, Context, FocusHandle, IntoElement, KeyDownEvent,
    KeyUpEvent, Render, TitlebarOptions, Window, WindowBounds, WindowOptions, canvas, div,
    prelude::*, px, size,
};

use crate::core::constants::MAX_LEVEL;
use crate::core::game::{Game, GameEffect, GameState, INSTRUCTIONS};
use crate::core::input::Btn;
use crate::render::draw_world::{WorldRenderState, render_world};
use crate::render::particles::ParticleSystem;
use crate::render::ui::{UiAction, render_hud, render_ui};

struct AppInner {
    game: Game,
    world: WorldRenderState,
    particles: ParticleSystem,
    acc_ms: f32,
    last_frame: Instant,
    splash_ms: f32,
}

impl AppInner {
    fn new() -> Self {
        let mut game = Game::new();
        game.ensure_level(1);
        Self {
            game,
            world: WorldRenderState::new(),
            particles: ParticleSystem::new(),
            acc_ms: 0.0,
            last_frame: Instant::now(),
            splash_ms: 0.0,
        }
    }

    fn flush_effects(&mut self) {
        let effects: Vec<GameEffect> = self.game.pending_effects.drain(..).collect();
        for eff in effects {
            match eff {
                GameEffect::Pop(x, y) => {
                    self.particles.emit_pop(x as f32, y as f32, 24);
                    self.world.screen_shake = 12.0;
                }
                GameEffect::Hoop(x, y) => {
                    self.particles.emit_sparkles(x as f32, y as f32, 0xffd700, 16);
                }
                GameEffect::Checkpoint(x, y) => {
                    self.particles.emit_sparkles(x as f32, y as f32, 0x00e676, 20);
                }
                GameEffect::Pickup(x, y) => {
                    self.particles.emit_sparkles(x as f32, y as f32, 0xffd54f, 14);
                }
            }
        }
    }

    fn handle_menu_keys(&mut self) {
        let up = self.game.input.pressed_now(Btn::UP);
        let down = self.game.input.pressed_now(Btn::DOWN);
        let left = self.game.input.pressed_now(Btn::LEFT);
        let right = self.game.input.pressed_now(Btn::RIGHT);
        let ok = self.game.input.pressed_now(Btn::CROSS);
        let back = self.game.input.pressed_now(Btn::CIRCLE);
        let start = self.game.input.pressed_now(Btn::START);

        match self.game.state {
            GameState::Splash => {
                if ok || start || up {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.input.consume_pressed(Btn::START);
                    self.game.input.consume_pressed(Btn::UP);
                    self.game.state = GameState::Menu;
                    self.splash_ms = 0.0;
                }
            }
            GameState::Menu => {
                if up {
                    self.game.input.consume_pressed(Btn::UP);
                    self.game.menu_nav(true, false, false);
                }
                if down {
                    self.game.input.consume_pressed(Btn::DOWN);
                    self.game.menu_nav(false, true, false);
                }
                if ok || start {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.input.consume_pressed(Btn::START);
                    self.game.menu_nav(false, false, true);
                }
            }
            GameState::LevelSelect => {
                let mut sel = self.game.selected_level;
                let cols = 5;
                if left && sel > 1 {
                    sel -= 1;
                    self.game.input.consume_pressed(Btn::LEFT);
                }
                if right && sel < MAX_LEVEL {
                    sel += 1;
                    self.game.input.consume_pressed(Btn::RIGHT);
                }
                if up && sel > cols {
                    sel -= cols;
                    self.game.input.consume_pressed(Btn::UP);
                }
                if down && sel + cols <= MAX_LEVEL {
                    sel += cols;
                    self.game.input.consume_pressed(Btn::DOWN);
                }
                self.game.selected_level = sel;
                if ok {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.start_level(sel, true);
                }
                if back || start {
                    self.game.input.consume_pressed(Btn::CIRCLE);
                    self.game.input.consume_pressed(Btn::START);
                    self.game.state = GameState::Menu;
                }
            }
            GameState::HighScore => {
                if ok || back || start {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.input.consume_pressed(Btn::CIRCLE);
                    self.game.input.consume_pressed(Btn::START);
                    self.game.state = GameState::Menu;
                }
            }
            GameState::Instructions => {
                if left {
                    self.game.input.consume_pressed(Btn::LEFT);
                    self.game.instruction_page = self.game.instruction_page.saturating_sub(1);
                }
                if right {
                    self.game.input.consume_pressed(Btn::RIGHT);
                    self.game.instruction_page = (self.game.instruction_page + 1).min(INSTRUCTIONS.len() - 1);
                }
                if ok || back || start {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.input.consume_pressed(Btn::CIRCLE);
                    self.game.input.consume_pressed(Btn::START);
                    self.game.state = GameState::Menu;
                }
            }
            GameState::Complete => {
                if ok || start {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.input.consume_pressed(Btn::START);
                    if self.game.selected_level < MAX_LEVEL {
                        let next = self.game.selected_level + 1;
                        self.game.start_level(next, false);
                    } else {
                        self.game.state = GameState::GameOver;
                    }
                }
                if back || down {
                    self.game.input.consume_pressed(Btn::CIRCLE);
                    self.game.input.consume_pressed(Btn::DOWN);
                    self.game.state = GameState::Menu;
                }
            }
            GameState::GameOver => {
                if ok || start || back {
                    self.game.input.consume_pressed(Btn::CROSS);
                    self.game.input.consume_pressed(Btn::START);
                    self.game.input.consume_pressed(Btn::CIRCLE);
                    self.game.state = GameState::Menu;
                }
            }
            GameState::Game => {}
        }
    }
}

struct BounceApp {
    inner: Rc<RefCell<AppInner>>,
    focus_handle: FocusHandle,
}

impl BounceApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        Self {
            inner: Rc::new(RefCell::new(AppInner::new())),
            focus_handle,
        }
    }

    fn handle_ui_action(&mut self, action: UiAction) {
        let mut s = self.inner.borrow_mut();
        match action {
            UiAction::SplashContinue => {
                s.game.state = GameState::Menu;
                s.splash_ms = 0.0;
            }
            UiAction::MenuPick(i) => {
                s.game.menu_sel = i;
                s.game.menu_nav(false, false, true);
            }
            UiAction::SelectLevel(lvl) => {
                s.game.selected_level = lvl;
                s.game.start_level(lvl, true);
            }
            UiAction::BackToMenu => {
                s.game.state = GameState::Menu;
            }
            UiAction::NextLevel => {
                if s.game.selected_level < MAX_LEVEL {
                    let next = s.game.selected_level + 1;
                    s.game.start_level(next, false);
                } else {
                    s.game.state = GameState::GameOver;
                }
            }
            UiAction::InstPrev => {
                s.game.instruction_page = s.game.instruction_page.saturating_sub(1);
            }
            UiAction::InstNext => {
                s.game.instruction_page = (s.game.instruction_page + 1).min(INSTRUCTIONS.len() - 1);
            }
        }
    }
}

impl Render for BounceApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.request_animation_frame();

        const FIXED_MS: f32 = 30.0;
        let (delta_ms, interp_alpha, in_game, anim_time) = {
            let mut s = self.inner.borrow_mut();
            let now = Instant::now();
            let dt = (now - s.last_frame).as_secs_f32() * 1000.0;
            let dt = dt.clamp(0.0, 100.0);
            s.last_frame = now;

            s.handle_menu_keys();

            if s.game.state == GameState::Game {
                s.acc_ms += dt;
                let mut steps = 0;
                while s.acc_ms >= FIXED_MS && steps < 4 {
                    s.game.update_fixed();
                    s.acc_ms -= FIXED_MS;
                    steps += 1;
                }
                if steps == 4 {
                    s.acc_ms = 0.0;
                }
                if steps > 0 {
                    s.game.input.end_frame();
                }
                s.flush_effects();
                if s.game.cam_snap {
                    s.world.cam_initialized = false;
                    s.game.cam_snap = false;
                }
                let alpha = s.acc_ms / FIXED_MS;
                (dt, alpha, true, s.world.anim_time)
            } else {
                if s.game.state == GameState::Splash {
                    s.splash_ms += dt;
                    if s.splash_ms >= 4500.0 {
                        s.game.state = GameState::Menu;
                        s.splash_ms = 0.0;
                    }
                }
                s.acc_ms = 0.0;
                s.world.cam_initialized = false;
                s.world.anim_time += 0.03 * (dt / 33.333);
                s.particles.clear();
                s.game.input.end_frame();
                (dt, 1.0, false, s.world.anim_time)
            }
        };

        let inner_for_canvas = self.inner.clone();
        let inner_for_down = self.inner.clone();
        let inner_for_up = self.inner.clone();

        div()
            .size_full()
            .relative()
            .track_focus(&self.focus_handle)
            .on_key_down(move |ev: &KeyDownEvent, _, _| {
                if !ev.is_held {
                    inner_for_down.borrow_mut().game.input.key_down(&ev.keystroke.key);
                }
            })
            .on_key_up(move |ev: &KeyUpEvent, _, _| {
                inner_for_up.borrow_mut().game.input.key_up(&ev.keystroke.key);
            })
            .when(in_game, |el| {
                let s = self.inner.borrow();
                el.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let mut s = inner_for_canvas.borrow_mut();
                            let AppInner {
                                ref game,
                                ref mut world,
                                ref mut particles,
                                ..
                            } = *s;
                            render_world(window, bounds, game, world, particles, interp_alpha, delta_ms);
                        },
                    )
                    .size_full(),
                )
                .child(render_hud(&s.game))
            })
            .when(!in_game, |el| {
                let s = self.inner.borrow();
                el.child(render_ui(&s.game, anim_time, cx, Self::handle_ui_action))
            })
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let _ = cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        });

        let bounds = Bounds::centered(None, size(px(960.0), px(544.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Bounce Zero".into()),
                    ..Default::default()
                }),
                focus: true,
                ..Default::default()
            },
            |window, cx| cx.new(|cx| BounceApp::new(window, cx)),
        )
        .unwrap();
    });
}
