# AppleSkin as a WebAssembly mod, with five features from a public wasm port

## Why

AppleSkin was a native mod: each player's launcher had to compile it, or our native client had to carry it. It uses
only the mod API, so it can be a WebAssembly mod: one file for every system, no compile, no consent. The owner
approved the move and the features on 2026-12-09 ("move it to wasm" and add the improvements).

A public wasm port, iuaiti's AppleSkin-WASM (MIT), has features that ours lacks. We take five of them, in our own
structure.

## What changes

- The mod is built to WebAssembly. The `[native]` table goes; the mod id stays `appleskin`, so the settings and
  the pack still match. horizon-server's `mods.toml` lists it as `[[wasm]]`, not `[[native]]`.
- The food tooltip reserves its room with a tooltip image (`render_tooltip_gather_components`), not blank lines.
- The food overlays hide while the player rides a mount (the mount's hearts take the food row's place).
- An F3 debug entry `appleskin:food_stats` shows the hunger and the saturation.
- A food with a harmful effect (rotten flesh, a spider eye) shows rotten food icons. The health preview counts the
  regeneration of every consume effect, and hides under poison, wither or regeneration.
- The HUD anchors are whole pixels, as the game's own (`width / 2` cut to an integer).
- The language files come from the original AppleSkin translations, for the keys we use.

## Non-goals

- The exhaustion strip stays hidden: on our server the client's value is stale (the owner's decision,
  2026-12-07). The F3 line leaves out the exhaustion for the same reason.
- Our settings stay as they are; the reference's settings are not taken.
- No vanilla animation jitter of the icons (the reference copies the game's random jitter).
- No `icons.png` atlas: our pixel icons stay (soufied's, MIT); the rotten icon is our own colour change of them.
- `side` stays `both` (see design).
