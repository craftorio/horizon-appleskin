//! The HUD overlay over vanilla's food and health rows (was soufied's `bar.rs`): the saturation icons and the held
//! food preview, drawn with `fill` from the pixel icons of `icons.rs`.
use crate::food::hunger;
use crate::{icons, options, runtime as aps};
use mod_api::{ClientHost, DrawContext};
use std::sync::Mutex;

#[derive(Clone, Copy)]
struct Shown {
    food: i32,
    saturation: f32,
    eaten: aps::Eaten,
    health: f32,
    heal: f32,
}

struct Fade {
    alpha: f32,
    last_ms: u64,
    shown: Option<Shown>,
}

static FADE: Mutex<Fade> = Mutex::new(Fade {
    alpha: 0.0,
    last_ms: 0,
    shown: None,
});

/// `now` is the game's clock (`ClientHost::millis`): a WebAssembly mod has no system clock.
fn advance(current: Option<Shown>, now: u64) -> (f32, Option<Shown>) {
    let mut fade = FADE.lock().unwrap_or_else(|e| e.into_inner());
    let dt = if fade.last_ms == 0 {
        0.0
    } else {
        now.saturating_sub(fade.last_ms).min(100) as f32
    };
    fade.last_ms = now;
    fade.alpha = aps::approach(fade.alpha, if current.is_some() { 1.0 } else { 0.0 }, dt);
    if let Some(s) = current {
        fade.shown = Some(s);
    } else if fade.alpha <= 0.0 {
        fade.shown = None;
    }
    (fade.alpha, fade.shown)
}

/// The food row's right edge, the health row's left edge, and the rows' top, in GUI pixels.
fn anchors(draw: &dyn DrawContext) -> (f32, f32, f32) {
    let [w, h] = draw.size();
    (
        w / 2.0 + aps::FOOD_RIGHT,
        w / 2.0 - aps::FOOD_RIGHT,
        h - aps::FOOD_ROW_BOTTOM,
    )
}

pub fn sprite(draw: &mut dyn DrawContext, x: f32, y: f32, grid: &[&str], half: bool, look: (f32, f32)) {
    let (dim, alpha) = look;
    let cols = if half { aps::ICON_HALF_COLS } else { aps::ICON as usize };
    for (row, line) in grid.iter().enumerate() {
        let line = line.as_bytes();
        let mut col = 0;
        while col < cols {
            let ch = line[col];
            let start = col;
            while col < cols && line[col] == ch {
                col += 1;
            }
            if ch != b'.' {
                let argb = aps::fade(aps::dim(icons::color(ch), dim), alpha);
                draw.fill([x + start as f32, y + row as f32, (col - start) as f32, 1.0], argb);
            }
        }
    }
}

fn preview(draw: &mut dyn DrawContext, s: Shown, level: f32) {
    let (right, left, top) = anchors(draw);
    let look = (aps::PREVIEW_DIM, level);

    let food: Vec<(usize, bool)> = aps::food_icons(s.food, s.eaten.food).collect();
    for &(i, half) in &food {
        let x = right - aps::ICON - aps::ICON_STEP * i as f32;
        sprite(draw, x, top, icons::FOOD, half, look);
    }

    let from = aps::saturation_gain_start(s.saturation);
    for (i, frame) in aps::saturation_icons(s.eaten.saturation) {
        if i < from || food.iter().any(|&(j, _)| j == i) {
            continue;
        }
        let x = right - aps::ICON - aps::ICON_STEP * i as f32;
        sprite(draw, x, top, icons::SATURATION[frame], false, look);
    }

    if s.health > 0.0 && s.health < aps::MAX_HEALTH {
        let faint = (aps::PREVIEW_DIM, level * aps::CEILING_ALPHA);
        for (i, half) in aps::heart_icons(s.health, aps::MAX_HEALTH) {
            let x = left + aps::ICON_STEP * i as f32;
            sprite(draw, x, top, icons::HEART, half, faint);
        }
    }
    if s.heal > 0.0 {
        let modified = (s.health + s.heal).min(aps::MAX_HEALTH);
        for (i, half) in aps::heart_icons(s.health, modified) {
            let x = left + aps::ICON_STEP * i as f32;
            sprite(draw, x, top, icons::HEART, half, look);
        }
    }
}

/// `gui_layer_post` of `minecraft:player_health`: the whole overlay.
pub fn bar(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let now = host.millis();
    let Some(h) = hunger(host) else {
        let _ = advance(None, now);
        return;
    };
    let opts = options(host);
    let (right, _, top) = anchors(draw);
    let shown_exhaustion = aps::exhaustion_shown(h.exhaustion_visible, h.exhaustion);

    if opts.exhaustion
        && let Some(e) = shown_exhaustion
    {
        // Craftorio: one even strip instead of a checkerboard of single pixels.
        let width = aps::strip_width(e) as f32;
        draw.fill([right - width, top, width, aps::STRIP_HEIGHT as f32], aps::STRIP_COLOR);
    }

    if opts.saturation {
        for (i, frame) in aps::saturation_icons(h.saturation) {
            let x = right - aps::ICON - aps::ICON_STEP * i as f32;
            sprite(draw, x, top, icons::SATURATION[frame], false, (1.0, 1.0));
        }
    }

    let current = match h.held {
        Some((nutrition, added)) if opts.preview => {
            let eaten = aps::eaten(h.food, h.saturation, nutrition, added);
            // A client can't read the difficulty or the natural_regeneration rule through the
            // API: they are taken as not peaceful and on, as on most servers.
            let allowed = h.food < 18 && h.health > 0.0 && h.health < aps::MAX_HEALTH && !h.regeneration_blocked;
            let heal = if allowed {
                aps::estimated_heal(eaten.food, eaten.saturation, shown_exhaustion.unwrap_or(0.0), true)
                    + h.held_regeneration.map_or(0.0, |(d, a)| aps::regeneration_heal(d, a))
            } else {
                0.0
            };
            Some(Shown {
                food: h.food,
                saturation: h.saturation,
                eaten,
                health: h.health,
                heal,
            })
        }
        _ => None,
    };

    let (alpha, shown) = advance(current, now);
    let level = aps::brightness(opts.animation, current.is_some(), alpha, u128::from(now));
    if let Some(s) = shown.filter(|_| level > 0.0) {
        preview(draw, s, level);
    }
}
