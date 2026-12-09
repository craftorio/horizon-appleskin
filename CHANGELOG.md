# Changelog

## 0.3.0
- A WebAssembly mod: one file for every system, no build step. The mod id stays `appleskin`, so the settings stay.
- The food tooltip reserves its room with a tooltip image, not blank lines.
- The food overlays are hidden while you ride a mount.
- An F3 entry `appleskin:food_stats` with the hunger and the saturation.
- A food with a harmful effect shows rotten (green) food icons; the health preview counts the regeneration of all the
  food's effects.
- The HUD anchors are whole pixels: on an odd GUI width the overlay stays on the icons.
- The setting names in 19 more languages, from the original AppleSkin.
- The ways of the tooltip, the mount check, the F3 entry, the rotten foods and the anchors come from iuaiti's
  AppleSkin-WASM (MIT).

## Craftorio, before 0.3.0
- A food tooltip. Hovering a food item shows the hunger it restores (half icons for odd values) and its saturation
  as icons. New setting "Food Tooltip" (on by default). Ukrainian language file added.
- The exhaustion strip is hidden: on our server the client's value is stale.

## 0.2.0
- soufied's port rewritten on Horizon's mod API alone (no mixins), for Nightly 2026-11-22. The
  logic and icons are unchanged; the hunger read and drawing use the API, and the settings are on
  Options > Mods > AppleSkin.
- Confirmed working in game on Nightly 2026-11-22.

## 0.1.3 (soufied)
- The original Horizon port, a mixin mod.
