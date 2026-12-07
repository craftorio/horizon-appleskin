//! AppleSkin for Horizon Nightly 2026-11-22, on the mod API alone (no game internals, no mixins),
//! so the launcher builds it without the horizon-mixins tool.
//!
//! `runtime.rs` (the logic) and `icons.rs` (the 9x9 icons) are soufied's port unchanged. This file
//! replaces its game glue: the hunger read (`hunger.rs`) now comes from the API's player, living
//! and item reads, and the drawing (`bar.rs`) runs in `gui_layer_post` after vanilla's
//! `minecraft:player_health` layer (the health, armour, food and air rows), with `fill`.
mod icons;
mod tooltip;
// soufied's settings-page helpers (labels, cycling) stay for the tests; the API draws the page.
#[allow(dead_code)]
mod runtime;

use mod_api::{
    ClientHost, DrawContext, Flow, GuiLayerPostEvent, Hand, Hooks, ItemStack, ItemTooltipEvent,
    Registrar, RegistrationContext, RenderTooltipPreEvent, ScreenRenderPostEvent, SettingSpec, Tag,
};
use runtime as aps;
use std::sync::Mutex;

#[derive(Default)]
struct Mod;

// ---- settings: Options > Mods > AppleSkin ------------------------------------------------------

const ANIMATIONS: [&str; 3] = ["fade", "pulse", "both"];

fn specs() -> Vec<SettingSpec> {
    let l = |k: &str| format!("appleskin.setting.{k}");
    vec![
        SettingSpec::toggle(aps::KEYS[0], l(aps::KEYS[0]), true),
        SettingSpec::toggle(aps::KEYS[1], l(aps::KEYS[1]), true),
        SettingSpec::toggle(aps::KEYS[2], l(aps::KEYS[2]), true),
        SettingSpec::toggle(aps::KEYS[3], l(aps::KEYS[3]), true),
        SettingSpec::choice(
            aps::ANIMATION_KEY,
            l(aps::ANIMATION_KEY),
            ANIMATIONS
                .iter()
                .map(|a| format!("appleskin.animation.{a}")),
            2,
        ),
    ]
}

/// The settings in the text form `Options::from_settings` reads (`on` / `off`, an animation code).
fn options(host: &dyn ClientHost) -> aps::Options {
    aps::Options::from_settings(|key| {
        if key == aps::ANIMATION_KEY {
            let i = host.setting_choice(key)? as usize;
            ANIMATIONS.get(i).map(|a| (*a).to_owned())
        } else {
            host.setting_bool(key)
                .map(|on| aps::flag_text(on).to_owned())
        }
    })
}

// ---- the hunger read (was hunger.rs) -----------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct Hunger {
    food: i32,
    saturation: f32,
    exhaustion: f32,
    /// The client knows the exhaustion: vanilla never sends it, so on a server it reads 0 and the
    /// strip stays hidden rather than showing a wrong value.
    exhaustion_visible: bool,
    health: f32,
    /// The held food's nutrition and the saturation it adds.
    held: Option<(u32, f32)>,
    /// The held food's regeneration effect: duration, amplifier.
    held_regeneration: Option<(i32, i32)>,
    regeneration_blocked: bool,
}

fn number(tag: Option<&Tag>) -> Option<f32> {
    match tag? {
        Tag::Byte(v) => Some(f32::from(*v)),
        Tag::Short(v) => Some(f32::from(*v)),
        Tag::Int(v) => Some(*v as f32),
        Tag::Long(v) => Some(*v as f32),
        Tag::Float(bits) => Some(f32::from_bits(*bits)),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
        _ => None,
    }
}

fn text(tag: Option<&Tag>) -> Option<String> {
    match tag? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// `minecraft:food` of the stack's item: nutrition and saturation.
fn food_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<(u32, f32)> {
    let food = host.item_default_component(stack.item(), "minecraft:food")?;
    let nutrition = number(food.get("nutrition")).unwrap_or(0.0).max(0.0) as u32;
    let saturation = number(food.get("saturation")).unwrap_or(0.0);
    Some((nutrition, saturation))
}

/// The regeneration a food applies when eaten (`minecraft:consumable`, `apply_effects`), such as
/// a golden apple's.
fn regeneration_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<(i32, i32)> {
    let consumable = host.item_default_component(stack.item(), "minecraft:consumable")?;
    let Some(Tag::List(effects)) = consumable.get("on_consume_effects") else {
        return None;
    };
    effects.iter().find_map(|effect| {
        let Some(Tag::List(list)) = effect.get("effects") else {
            return None;
        };
        list.iter().find_map(|e| {
            let id = text(e.get("id"))?;
            (id == "minecraft:regeneration" || id == "regeneration").then(|| {
                let duration = number(e.get("duration")).unwrap_or(1.0) as i32;
                let amplifier = number(e.get("amplifier")).unwrap_or(0.0) as i32;
                (duration, amplifier)
            })
        })
    })
}

fn hunger(host: &dyn ClientHost) -> Option<Hunger> {
    let player = host.local_player()?;
    if player.is_creative(host).unwrap_or(false) || player.is_spectator(host).unwrap_or(false) {
        return None;
    }
    let food = player.food(host)?;
    let living = host.living(player.entity())?;
    let health = living.health(host)?;
    // The food in the main hand, else the off hand, as AppleSkin looks.
    let held = [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|hand| living.hand_item(host, hand))
        .find_map(|stack| food_of(host, &stack).map(|f| (f, regeneration_of(host, &stack))));
    let blocked = living.effects(host).unwrap_or_default().iter().any(|e| {
        let id = e.id.id(host);
        ["poison", "wither", "regeneration"]
            .iter()
            .any(|b| id == *b || id == format!("minecraft:{b}"))
    });
    Some(Hunger {
        food: food.level,
        saturation: food.saturation,
        exhaustion: food.exhaustion,
        // Craftorio: on our server the client's exhaustion is stale (it fills and never drops), so the
        // strip is never shown.
        exhaustion_visible: false,
        health,
        held: held.map(|(f, _)| f),
        held_regeneration: held.and_then(|(_, r)| r),
        regeneration_blocked: blocked,
    })
}

// ---- drawing (was bar.rs) ----------------------------------------------------------------------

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
    last_ms: u128,
    shown: Option<Shown>,
}

static FADE: Mutex<Fade> = Mutex::new(Fade {
    alpha: 0.0,
    last_ms: 0,
    shown: None,
});

fn wall_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

fn advance(current: Option<Shown>, now: u128) -> (f32, Option<Shown>) {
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

fn sprite(draw: &mut dyn DrawContext, x: f32, y: f32, grid: &[&str], half: bool, look: (f32, f32)) {
    let (dim, alpha) = look;
    let cols = if half {
        aps::ICON_HALF_COLS
    } else {
        aps::ICON as usize
    };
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
                draw.fill(
                    [x + start as f32, y + row as f32, (col - start) as f32, 1.0],
                    argb,
                );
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

fn bar(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Some(h) = hunger(host) else {
        let _ = advance(None, wall_millis());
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
        draw.fill(
            [right - width, top, width, aps::STRIP_HEIGHT as f32],
            aps::STRIP_COLOR,
        );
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
            let allowed = h.food < 18
                && h.health > 0.0
                && h.health < aps::MAX_HEALTH
                && !h.regeneration_blocked;
            let heal = if allowed {
                aps::estimated_heal(
                    eaten.food,
                    eaten.saturation,
                    shown_exhaustion.unwrap_or(0.0),
                    true,
                ) + h
                    .held_regeneration
                    .map_or(0.0, |(d, a)| aps::regeneration_heal(d, a))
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

    let now = wall_millis();
    let (alpha, shown) = advance(current, now);
    let level = aps::brightness(opts.animation, current.is_some(), alpha, now);
    if let Some(s) = shown.filter(|_| level > 0.0) {
        preview(draw, s, level);
    }
}

// ---- the hooks ---------------------------------------------------------------------------------

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The settings on Options > Mods > AppleSkin.
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let _ = cx;
        for spec in specs() {
            let _ = r.register_setting(spec);
        }
    }

    /// After vanilla's health, armour, food and air rows: AppleSkin's overlay on them. (F1 hides
    /// the layer, and then this doesn't fire.)
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer != "minecraft:player_health" || !host.on(aps::ID) {
            return;
        }
        bar(host, event.draw);
    }

    /// The blank lines a food's tooltip keeps for its icons (see `tooltip.rs`).
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        tooltip::add_lines(host, event);
    }

    /// Where the food tooltip's icon rows are, once the tooltip is laid out.
    fn render_tooltip_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipPreEvent<'_>,
    ) -> Flow {
        tooltip::note(
            host,
            event.stack,
            event.elements,
            (event.place.x as f32, event.place.y as f32),
            (event.screen_width as f32, event.screen_height as f32),
        );
        Flow::Continue
    }

    /// The food tooltip's icons, over the screen and its tooltips.
    fn screen_render_post(&self, _host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        tooltip::draw(event.draw, event.screen.mouse);
    }
}
