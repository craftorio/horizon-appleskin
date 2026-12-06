# AppleSkin for Horizon (mod API)

Food and saturation at a glance: saturation, exhaustion and what the food in your hand would restore,
drawn over the food bar. A port of [AppleSkin](https://github.com/squeek502/AppleSkin) by squeek502,
from soufied's Horizon port, rewritten on Horizon's mod API (no mixins) for **Horizon Nightly 2026-11-22** (f1bb66f, mod API 0.2).

Unofficial: not made or supported by the original authors or the Horizon team.

## Install

**From the launcher (recommended):** select your instance, then **Mods > Add from GitHub**, paste
`https://github.com/Zeropainter2386/appleskin-horizon` and confirm (it isn't reviewed by the Horizon team, so
the launcher asks you to allow native code once). Then **Mods > Build**. The launcher can update it
from later releases.

Command line: `horizon-launcher mods add-github https://github.com/Zeropainter2386/appleskin-horizon --trust-native-code`

**By hand:** download `appleskin-<version>.hmod` from [Releases](../../releases), put it in
`%APPDATA%\horizon\horizon-native-mods\` (remove older `appleskin-*.hmod`), add the line
`mod.appleskin:true` to `%APPDATA%\horizon\horizon-mods.txt`, then **Mods > Build**.

If Build can't download the SDK, start the launcher with the mirror (PowerShell):
`$env:HORIZON_SDK_BASE = "https://horizon-mirror.nikitagrimm.de"; horizon-launcher`

## What it does (Options > Mods > AppleSkin)

- **Saturation Icons**: yellow outlines over the food icons show your saturation.
- **Held Food Preview**: hold a food: what it would add blinks on the food bar, and the health it
  would heal blinks on the hearts (Fade, Pulse or both).
- **Exhaustion Strip**: a thin strip over the food bar fills as you get hungry (single player).

## Limits

- On servers the exhaustion strip stays hidden: vanilla servers don't send exhaustion.
- The heal estimate assumes natural regeneration is on and the game isn't on peaceful (a client
  can't read those through the mod API).
- A food with a changed food component (a server's custom food) shows its default values.

## Building from source

The mod is the folder [`appleskin/`](appleskin): a Horizon mod folder (`horizon-mod.toml`, `Cargo.toml`,
`Cargo.lock`, `src/`, `assets/`). Pack it with `python tools/pack_hmod.py appleskin out/appleskin.hmod`; the
launcher compiles it on **Mods > Build**. It uses the mod API only (no `[[native.mixin]]` rows), so no
horizon-mixins tool is needed. [`appleskin/PORT-NOTES.md`](appleskin/PORT-NOTES.md) says what changed from the
port it is based on.

## Licence and credits

MIT for this port ([LICENSE](LICENSE), [NOTICE](NOTICE)); AppleSkin itself is released under the Unlicense.

- **AppleSkin** by squeek502 and contributors (Unlicense).
- **Horizon port 0.1.3**: soufied (github.com/soufied/AppleSkin-Horizon, MIT).
- **Mod API rewrite**: Zeropainter2386.

See [CHANGELOG.md](CHANGELOG.md) for the versions.
