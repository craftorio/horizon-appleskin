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
    /// The food has a harmful effect: rotten food icons.
    rotten: bool,
}

struct Fade {
    alpha: f32,
    last_ms: u64,
    shown: Option<Shown>,
}

/// Whether the mount's hearts take the food row's place this frame. The game draws `minecraft:vehicle_health`
/// only while the player rides a mount with hearts, before `minecraft:player_health` in the same frame; the
/// hotbar comes before both. The way comes from iuaiti's AppleSkin-WASM (MIT).
#[derive(Debug, Default)]
pub struct Mount {
    riding: bool,
}

impl Mount {
    /// `gui_layer_pre` of each HUD layer.
    pub fn layer(&mut self, layer: &str) {
        match layer {
            "minecraft:hotbar" => self.riding = false,
            "minecraft:vehicle_health" => self.riding = true,
            _ => {}
        }
    }

    /// Read once in a frame, at `minecraft:player_health`: a frame with no mount layer reads false.
    pub fn take(&mut self) -> bool {
        std::mem::take(&mut self.riding)
    }
}

pub static MOUNT: Mutex<Mount> = Mutex::new(Mount { riding: false });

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

/// The food row's right edge, the health row's left edge, and the rows' top, in whole GUI pixels. The centre is
/// `width / 2` cut to an integer, as the game's own rows: on an odd width the overlay stays on them. After iuaiti's
/// AppleSkin-WASM (MIT).
pub fn bar_anchors([w, h]: [f32; 2]) -> (f32, f32, f32) {
    let centre = (w.max(0.0) / 2.0).floor();
    (
        centre + aps::FOOD_RIGHT,
        centre - aps::FOOD_RIGHT,
        h.floor() - aps::FOOD_ROW_BOTTOM,
    )
}

fn anchors(draw: &dyn DrawContext) -> (f32, f32, f32) {
    bar_anchors(draw.size())
}

pub fn sprite(draw: &mut dyn DrawContext, x: f32, y: f32, grid: &[&str], half: bool, look: (f32, f32)) {
    sprite_in(draw, (x, y), grid, half, look, &icons::PALETTE);
}

/// A grid of `icons.rs` in the colours of `palette` (`icons::PALETTE`, or `icons::ROTTEN` for a rotten food).
pub fn sprite_in(
    draw: &mut dyn DrawContext,
    (x, y): (f32, f32),
    grid: &[&str],
    half: bool,
    look: (f32, f32),
    palette: &[u32; icons::COLORS],
) {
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
                let argb = aps::fade(aps::dim(icons::color_in(palette, ch), dim), alpha);
                draw.fill([x + start as f32, y + row as f32, (col - start) as f32, 1.0], argb);
            }
        }
    }
}

/// `food_row`: false while the mount's hearts take the food row's place; the hearts' preview stays.
fn preview(draw: &mut dyn DrawContext, s: Shown, level: f32, food_row: bool) {
    let (right, left, top) = anchors(draw);
    let look = (aps::PREVIEW_DIM, level);
    if food_row {
        food_preview(draw, s, (right, top), look);
    }
    hearts_preview(draw, s, (left, top), level);
}

fn food_preview(draw: &mut dyn DrawContext, s: Shown, (right, top): (f32, f32), look: (f32, f32)) {
    let food: Vec<(usize, bool)> = aps::food_icons(s.food, s.eaten.food).collect();
    for &(i, half) in &food {
        let x = right - aps::ICON - aps::ICON_STEP * i as f32;
        sprite_in(draw, (x, top), icons::FOOD, half, look, icons::food_palette(s.rotten));
    }

    let from = aps::saturation_gain_start(s.saturation);
    for (i, frame) in aps::saturation_icons(s.eaten.saturation) {
        if i < from || food.iter().any(|&(j, _)| j == i) {
            continue;
        }
        let x = right - aps::ICON - aps::ICON_STEP * i as f32;
        sprite(draw, x, top, icons::SATURATION[frame], false, look);
    }
}

fn hearts_preview(draw: &mut dyn DrawContext, s: Shown, (left, top): (f32, f32), level: f32) {
    let look = (aps::PREVIEW_DIM, level);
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
    let riding = MOUNT.lock().unwrap_or_else(|e| e.into_inner()).take();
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

    if opts.saturation && !riding {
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
                    + h.held_effects_heal
            } else {
                0.0
            };
            Some(Shown {
                food: h.food,
                saturation: h.saturation,
                eaten,
                health: h.health,
                heal,
                rotten: h.held_rotten,
            })
        }
        _ => None,
    };

    let (alpha, shown) = advance(current, now);
    let level = aps::brightness(opts.animation, current.is_some(), alpha, u128::from(now));
    if let Some(s) = shown.filter(|_| level > 0.0) {
        preview(draw, s, level, !riding);
    }
}

#[cfg(test)]
mod tests {
    use super::{Mount, bar_anchors};

    #[test]
    fn the_anchors_are_whole_pixels() {
        assert_eq!(bar_anchors([480.0, 270.0]), (331.0, 149.0, 231.0));
        // An odd width: the centre is 213, not 213.5.
        assert_eq!(bar_anchors([427.0, 240.0]), (304.0, 122.0, 201.0));
        assert_eq!(bar_anchors([455.33, 256.5]), (318.0, 136.0, 217.0));
    }

    #[test]
    fn the_vehicle_layer_marks_a_frame_on_a_mount() {
        let mut mount = Mount::default();
        for layer in [
            "minecraft:hotbar",
            "minecraft:vehicle_health",
            "minecraft:contextual_info_bar",
        ] {
            mount.layer(layer);
        }
        assert!(mount.take());
        // The next frame without a mount.
        mount.layer("minecraft:hotbar");
        assert!(!mount.take());
    }

    #[test]
    fn a_frame_is_read_once() {
        let mut mount = Mount::default();
        mount.layer("minecraft:vehicle_health");
        assert!(mount.take());
        // No hotbar layer drew (a spectator, a hidden HUD): the flag does not stay.
        assert!(!mount.take());
    }
}
