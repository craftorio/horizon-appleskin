# AppleSkin 0.2.0: soufied's port rewritten on the 11-22 mod API

These are the notes of 0.2.0, a native mod. Since 0.3.0 the mod is a WebAssembly mod (README.md, CHANGELOG.md).

Original: AppleSkin by squeek502 (Unlicense). Horizon port 0.1.3: soufied
(github.com/soufied/AppleSkin-Horizon `bb8f2f4`, MIT, marked abandoned), made for Nightly `02c8607`.
LICENSE kept, NOTICE added.

Package: `out/appleskin-0.2.0.hmod` (native, no `[[native.mixin]]`). Status: type-checks against
the 11-22 SDK's `mod_api` (rustc 1.99.1, `tools/check-api-mod.sh`), no warnings; soufied's 24 unit
tests pass. Confirmed working in game on 11-22 (2026-12-05).

## What changed

| 0.1.3 | 0.2.0 |
|---|---|
| `runtime.rs`, `icons.rs` | unchanged (`src/runtime.rs`, `src/icons.rs`) |
| `hunger.rs` reads `Game` (player food, held item's food and consumable, gamerules, potions) | `lib.rs::hunger`: `local_player().food()`, `living(entity).health()` / `hand_item()` / `effects()`, `item_default_component(item, "minecraft:food" / "minecraft:consumable")` |
| `bar.rs` drawing with `native_fill` from a mixin on `native_gui_layer_post` | the same drawing with `DrawContext::fill` in the `gui_layer_post` hook, layer `minecraft:player_health` |
| own settings page (`native_mods`, `native_settings`, `native_settings_click` mixins) | Options > Mods > AppleSkin: 3 toggles and a choice (`SettingSpec`), same keys and defaults, labels in `assets/appleskin/lang/{en_us,ru_ru}.json` |

## Known differences / to check in game

- The client can't read the difficulty or the `natural_regeneration` rule through the API (both
  are server-side reads), so the heal estimate assumes not peaceful and natural regeneration on.
- Exhaustion: vanilla servers don't send it. The strip shows only when the client's value is above
  0 (single player); on a server it probably stays hidden, as soufied's did on servers.
- Food values come from the item's default components: a stack with a changed `food` component
  (a server's custom food) shows the default values.
- Off-hand food is previewed when the main hand holds none (AppleSkin's order).
