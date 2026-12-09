# AppleSkin for Horizon: credits

This mod is MIT ([LICENSE](LICENSE)). It comes from these works:

## AppleSkin

Copyright squeek502 and contributors. https://github.com/squeek502/AppleSkin

Released under the Unlicense (public domain). The idea, the logic of the food helper and the tooltip, and the
translations in `assets/appleskin/lang/` (all files but `en_us`, `ru_ru` and `uk_ua`, which are ours) come from it.
The translations were taken from the copies in iuaiti's AppleSkin-WASM (below), mapped to our setting keys.

## AppleSkin (Horizon native mod) 0.1.3

Copyright (c) 2026 @soufied. github.com/soufied/AppleSkin-Horizon, commit bb8f2f4.

Licensed under the MIT License. The author marked it abandoned: "You can do whatever you want with these mods".
Its logic (`src/runtime.rs`) and its pixel icons (`src/icons.rs`) are in this mod.

## AppleSkin 0.2.0 for Horizon Nightly 2026-11-22

soufied's port above, rewritten by Zeropainter2386 to use only Horizon's mod API, with no game internals or mixins
(github.com/Zeropainter2386/appleskin-horizon). Same licence. The hunger read (`src/food.rs`) and the drawing
(`src/hud.rs`) come from it.

## AppleSkin (Horizon WASM) 1.1.1

Copyright (c) 2026 Iuaititi, Copyright (c) 2026 Jorungandr. https://github.com/iuaiti/AppleSkin-WASM

Licensed under the MIT License. AppleSkin 0.3.0 takes these ways from it, in our own code: the tooltip's room from a
tooltip image of a marker item (`src/tooltip.rs`), no food overlays on a mount (`src/hud.rs`), the F3 entry
(`src/food.rs`), the consume effects and rotten foods (`src/effects.rs`), and the whole-pixel anchors
(`src/hud.rs`). No art comes from it: the rotten food icon is our own colour change of soufied's icon.

## Craftorio

The food tooltip, the WebAssembly port (0.3.0) and the changes marked "Craftorio" in the code are ours, under the
same licence. Not affiliated with squeek502, soufied, Zeropainter2386, Iuaititi, Mojang or Microsoft.
