//! AppleSkin for Horizon, a WebAssembly mod on the mod API alone (no game internals, no mixins).
//!
//! `runtime.rs` (the logic) and `icons.rs` (the 9x9 icons) come from soufied's port. `food.rs` reads the hunger and
//! the food values through the API, `hud.rs` draws the overlay in `gui_layer_post` after vanilla's
//! `minecraft:player_health` layer (the health, armour, food and air rows), and `tooltip.rs` draws a food's values on
//! its tooltip. This file has the settings and the hooks.
mod effects;
mod food;
mod hud;
mod icons;
mod tooltip;
// soufied's settings-page helpers (labels, cycling) stay for the tests; the API draws the page.
#[allow(dead_code)]
mod runtime;

use mod_api::{
    ClientHost, DebugEntry, DebugEntryLinesEvent, DebugGroup, Flow, GuiLayerPostEvent, GuiLayerPreEvent, Hooks,
    RegisterDebugEntriesEvent, Registrar, RegistrationContext, RenderTooltipGatherComponentsEvent,
    RenderTooltipPreEvent, ScreenRenderPostEvent, SettingSpec,
};
use runtime as aps;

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
            ANIMATIONS.iter().map(|a| format!("appleskin.animation.{a}")),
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
            host.setting_bool(key).map(|on| aps::flag_text(on).to_owned())
        }
    })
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

    /// The F3 entry `appleskin:food_stats`; it is switched on in the F3 options, as vanilla's.
    fn register_debug_entries(&self, _cx: &RegistrationContext, event: &mut RegisterDebugEntriesEvent<'_>) {
        event.entries.push(DebugEntry {
            id: food::DEBUG_ENTRY.to_owned(),
            group: DebugGroup::Position,
        });
    }

    /// The F3 entry's line.
    fn debug_entry_lines(&self, host: &dyn ClientHost, event: &mut DebugEntryLinesEvent<'_>) {
        if event.id == food::DEBUG_ENTRY {
            food::debug_lines(host, event.lines);
        }
    }

    /// Which HUD layers draw this frame: the mount's hearts take the food row's place.
    fn gui_layer_pre(&self, _host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        hud::MOUNT.lock().unwrap_or_else(|e| e.into_inner()).layer(event.layer);
        Flow::Continue
    }

    /// After vanilla's health, armour, food and air rows: AppleSkin's overlay on them. (F1 hides
    /// the layer, and then this doesn't fire.)
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer != "minecraft:player_health" || !host.on(aps::ID) {
            return;
        }
        hud::bar(host, event.draw);
    }

    /// The room a food's tooltip keeps for its icons (see `tooltip.rs`).
    fn render_tooltip_gather_components(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipGatherComponentsEvent<'_>,
    ) -> Flow {
        tooltip::gather(host, event.stack, event.elements);
        Flow::Continue
    }

    /// Where the food tooltip's icon rows are, once the tooltip is laid out.
    fn render_tooltip_pre(&self, host: &dyn ClientHost, event: &mut RenderTooltipPreEvent<'_>) -> Flow {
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
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        tooltip::draw(host, event.draw, event.screen.mouse);
    }
}
