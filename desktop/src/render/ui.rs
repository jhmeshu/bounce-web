use gpui::{Context, FontWeight, Hsla, IntoElement, MouseButton, div, prelude::*, px};

use crate::core::constants::MAX_LEVEL;
use crate::core::game::{ExitState, Game, GameState, INSTRUCTIONS};

use super::draw_world::{rgb, rgba};

pub fn render_hud(game: &Game) -> impl IntoElement {
    let total_rings = game.level.as_ref().map(|l| l.total_rings).unwrap_or(0);
    let remain_rings = total_rings.saturating_sub(game.num_rings);
    let ring_color = if remain_rings == 0 {
        rgb(0x00e676)
    } else {
        rgb(0xffd54f)
    };
    let score_str = format!("{:08}", game.score);
    let lives_count = game.num_lives.max(0) as usize;

    let max_bonus = game
        .player
        .speed_bonus_cntr
        .max(game.player.grav_bonus_cntr)
        .max(game.player.jump_bonus_cntr);
    let bonus_label = if game.player.speed_bonus_cntr > 0 {
        Some("SPEED")
    } else if game.player.grav_bonus_cntr > 0 {
        Some("GRAVITY")
    } else if game.player.jump_bonus_cntr > 0 {
        Some("JUMP")
    } else {
        None
    };

    let toast = if game.exit_state == ExitState::Open {
        Some("PORTAL OPEN — REACH THE EXIT!")
    } else if game.invincible {
        Some("CHEAT ACTIVE: INVINCIBLE")
    } else {
        None
    };

    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .w_full()
                .h(px(36.0))
                .px(px(16.0))
                .bg(rgba(0x0a0f1d, 0.90))
                .border_b_2()
                .border_color(rgba(0x00e5ff, 0.50))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(14.0))
                                .h(px(14.0))
                                .rounded_full()
                                .border_2()
                                .border_color(rgb(0xffc107)),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(ring_color)
                                .child(format!("RINGS: {remain_rings}")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.0))
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0xffffff))
                                .child(score_str),
                        )
                        .when_some(bonus_label, |el, label| {
                            let pct = ((max_bonus as f32 / 300.0) * 96.0).clamp(0.0, 96.0);
                            el.child(
                                div()
                                    .w(px(100.0))
                                    .h(px(14.0))
                                    .bg(rgb(0x1a233a))
                                    .border_1()
                                    .border_color(rgb(0x4fc3f7))
                                    .rounded(px(4.0))
                                    .relative()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(1.0))
                                            .top(px(1.0))
                                            .h(px(10.0))
                                            .w(px(pct))
                                            .bg(rgb(0xff7043))
                                            .rounded(px(3.0)),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xffffff))
                                            .child(label),
                                    ),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0xb0bec5))
                                .child(format!("LVL {} · LIVES:", game.selected_level)),
                        )
                        .children((0..lives_count).map(|_| {
                            div()
                                .w(px(12.0))
                                .h(px(12.0))
                                .rounded_full()
                                .bg(rgb(0xd32f2f))
                                .border_1()
                                .border_color(rgb(0x5d0000))
                        })),
                ),
        )
        .when_some(toast, |el, msg| {
            el.child(
                div()
                    .mt(px(8.0))
                    .px(px(20.0))
                    .py(px(6.0))
                    .rounded(px(16.0))
                    .bg(rgba(0x0d1b2a, 0.88))
                    .border_1()
                    .border_color(rgb(0x00e5ff))
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffeb3b))
                    .child(msg),
            )
        })
}

pub fn render_ui<T: 'static>(
    game: &Game,
    anim_time: f32,
    cx: &mut Context<T>,
    on_action: fn(&mut T, UiAction),
) -> impl IntoElement {
    match game.state {
        GameState::Splash => render_splash(anim_time, cx, on_action).into_any_element(),
        GameState::Menu => render_menu(game, cx, on_action).into_any_element(),
        GameState::LevelSelect => render_level_select(game, cx, on_action).into_any_element(),
        GameState::HighScore => render_panel(
            "HIGH SCORES",
            vec![
                (format!("Best Level: {} / {}", game.best_level, MAX_LEVEL), rgb(0xce93d8)),
                (format!("Top Score: {} PTS", game.best_score), rgb(0xffd54f)),
            ],
            "Enter or Esc = Back",
            cx,
            on_action,
            UiAction::BackToMenu,
        )
        .into_any_element(),
        GameState::Instructions => render_instructions(game, cx, on_action).into_any_element(),
        GameState::Complete => render_panel(
            "LEVEL COMPLETE!",
            vec![
                (format!("Level {} Cleared!", game.selected_level), rgb(0x00e676)),
                (format!("Total Score: {} PTS", game.score), rgb(0xce93d8)),
            ],
            "Enter = Next Level · Esc = Menu",
            cx,
            on_action,
            UiAction::NextLevel,
        )
        .into_any_element(),
        GameState::GameOver => {
            let mut lines = Vec::new();
            if game.new_best {
                lines.push(("★ NEW HIGH SCORE! ★".to_string(), rgb(0xffd54f)));
            }
            lines.push((format!("Final Score: {} PTS", game.score), rgb(0xff5252)));
            render_panel(
                "GAME OVER",
                lines,
                "Enter or Click = Main Menu",
                cx,
                on_action,
                UiAction::BackToMenu,
            )
            .into_any_element()
        }
        GameState::Game => div().into_any_element(),
    }
}

#[derive(Clone, Copy)]
pub enum UiAction {
    SplashContinue,
    MenuPick(usize),
    SelectLevel(usize),
    BackToMenu,
    NextLevel,
    InstPrev,
    InstNext,
}

fn render_splash<T: 'static>(
    anim_time: f32,
    cx: &mut Context<T>,
    on_action: fn(&mut T, UiAction),
) -> impl IntoElement {
    let bounce_y = (anim_time * 3.0).sin() * 14.0;
    div()
        .size_full()
        .bg(rgb(0x0c102b))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(18.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, _| on_action(this, UiAction::SplashContinue)),
        )
        .child(
            div()
                .mt(px(bounce_y))
                .w(px(64.0))
                .h(px(64.0))
                .rounded_full()
                .bg(rgb(0xd32f2f))
                .border_2()
                .border_color(rgb(0x4a0508))
                .relative()
                .child(
                    div()
                        .absolute()
                        .left(px(12.0))
                        .top(px(10.0))
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded_full()
                        .bg(rgba(0xffffff, 0.85)),
                ),
        )
        .child(
            div()
                .text_3xl()
                .font_weight(FontWeight::BLACK)
                .text_color(rgb(0xffffff))
                .child("BOUNCE RELOADED"),
        )
        .child(
            div()
                .text_base()
                .text_color(rgb(0x4fc3f7))
                .child("Press Enter or Click to Play"),
        )
}

fn render_menu<T: 'static>(
    game: &Game,
    cx: &mut Context<T>,
    on_action: fn(&mut T, UiAction),
) -> impl IntoElement {
    let items = ["Continue", "New game", "Select level", "High score", "Instructions"];
    div()
        .size_full()
        .bg(rgb(0x0d1124))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.0))
        .child(
            div()
                .mb(px(12.0))
                .text_3xl()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0xff5252))
                .child("BOUNCE RELOADED"),
        )
        .children(items.iter().enumerate().map(|(i, label)| {
            let sel = game.menu_sel == i;
            let disabled = i == 0 && !game.saved_in_progress;
            let bg = if sel { rgb(0xd32f2f) } else { rgb(0x1a2138) };
            let border = if sel { rgb(0xffcdd2) } else { rgb(0x2e3856) };
            let text_col = if disabled {
                rgb(0x616161)
            } else if sel {
                rgb(0xffffff)
            } else {
                rgb(0xcfd8dc)
            };
            div()
                .w(px(340.0))
                .h(px(44.0))
                .rounded(px(8.0))
                .bg(bg)
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .text_lg()
                .font_weight(if sel { FontWeight::BOLD } else { FontWeight::NORMAL })
                .text_color(text_col)
                .when(!disabled, |el| {
                    el.cursor_pointer().on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, _| on_action(this, UiAction::MenuPick(i))),
                    )
                })
                .child(*label)
        }))
        .child(
            div()
                .mt(px(14.0))
                .text_xs()
                .text_color(rgb(0x90a4ae))
                .child("↑ ↓ choose · Enter select · Esc/P pause in-game"),
        )
}

fn render_level_select<T: 'static>(
    game: &Game,
    cx: &mut Context<T>,
    on_action: fn(&mut T, UiAction),
) -> impl IntoElement {
    div()
        .size_full()
        .bg(rgb(0x0f1123))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(20.0))
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0xffffff))
                .child("SELECT LEVEL"),
        )
        .child(
            div()
                .w(px(420.0))
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(12.0))
                .children((1..=MAX_LEVEL).map(|lvl| {
                    let sel = game.selected_level == lvl;
                    div()
                        .w(px(72.0))
                        .h(px(56.0))
                        .rounded(px(10.0))
                        .bg(if sel { rgb(0xd32f2f) } else { rgb(0x1a2138) })
                        .border_2()
                        .border_color(if sel { rgb(0xffcdd2) } else { rgb(0x2e3856) })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0xffffff))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, _| {
                                on_action(this, UiAction::SelectLevel(lvl))
                            }),
                        )
                        .child(format!("{lvl}"))
                })),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0x90a4ae))
                .child("← → ↑ ↓ or Click to choose · Enter to start · Esc for menu"),
        )
}

fn render_instructions<T: 'static>(
    game: &Game,
    cx: &mut Context<T>,
    on_action: fn(&mut T, UiAction),
) -> impl IntoElement {
    let page = game.instruction_page.min(INSTRUCTIONS.len() - 1);
    let text = INSTRUCTIONS[page];
    div()
        .size_full()
        .bg(rgb(0x0f1123))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(560.0))
                .p(px(28.0))
                .rounded(px(16.0))
                .bg(rgba(0x1a1e36, 0.95))
                .border_2()
                .border_color(rgb(0x3f51b5))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(18.0))
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0xffffff))
                        .child(format!("INSTRUCTIONS ({}/{})", page + 1, INSTRUCTIONS.len())),
                )
                .child(div().w(px(80.0)).h(px(2.0)).bg(rgb(0x00e5ff)))
                .child(
                    div()
                        .w_full()
                        .min_h(px(84.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_base()
                        .text_color(rgb(0xce93d8))
                        .child(text),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.0))
                        .child(
                            div()
                                .px(px(14.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(rgb(0x2e3856))
                                .cursor_pointer()
                                .text_sm()
                                .text_color(rgb(0xffffff))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, _| {
                                        on_action(this, UiAction::InstPrev)
                                    }),
                                )
                                .child("← Prev"),
                        )
                        .child(
                            div()
                                .px(px(14.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(rgb(0xd32f2f))
                                .cursor_pointer()
                                .text_sm()
                                .text_color(rgb(0xffffff))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, _| {
                                        on_action(this, UiAction::BackToMenu)
                                    }),
                                )
                                .child("Menu"),
                        )
                        .child(
                            div()
                                .px(px(14.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(rgb(0x2e3856))
                                .cursor_pointer()
                                .text_sm()
                                .text_color(rgb(0xffffff))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, _| {
                                        on_action(this, UiAction::InstNext)
                                    }),
                                )
                                .child("Next →"),
                        ),
                ),
        )
}

fn render_panel<T: 'static>(
    title: &str,
    lines: Vec<(String, Hsla)>,
    footer: &str,
    cx: &mut Context<T>,
    on_action: fn(&mut T, UiAction),
    click_action: UiAction,
) -> impl IntoElement {
    div()
        .size_full()
        .bg(rgb(0x0f1123))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, _| on_action(this, click_action)),
        )
        .child(
            div()
                .w(px(520.0))
                .p(px(28.0))
                .rounded(px(16.0))
                .bg(rgba(0x1a1e36, 0.95))
                .border_2()
                .border_color(rgb(0x3f51b5))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0xffffff))
                        .child(title.to_string()),
                )
                .child(div().w(px(80.0)).h(px(2.0)).bg(rgb(0x00e5ff)))
                .children(lines.into_iter().map(|(txt, col)| {
                    div().text_lg().text_color(col).child(txt)
                }))
                .child(
                    div()
                        .mt(px(8.0))
                        .text_sm()
                        .text_color(rgb(0x90a4ae))
                        .child(footer.to_string()),
                ),
        )
}
