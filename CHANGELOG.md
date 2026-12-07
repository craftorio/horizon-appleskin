# Changelog

## Unreleased
- Craftorio: a food tooltip. Hovering a food item shows the hunger it restores (half icons for odd values) and
  its saturation as icons. New setting "Food Tooltip" (on by default). The mod API cannot draw inside the tooltip of
  an item the mod does not own, so the tooltip keeps blank lines and the icons draw over them after the screen.
  Ukrainian language file added.

## 0.2.0
- soufied's port rewritten on Horizon's mod API alone (no mixins), for Nightly 2026-11-22. The
  logic and icons are unchanged; the hunger read and drawing use the API, and the settings are on
  Options > Mods > AppleSkin.
- Confirmed working in game on Nightly 2026-11-22.

## 0.1.3 (soufied)
- The original Horizon port, a mixin mod.
