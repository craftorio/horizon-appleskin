# AppleSkin for Horizon

Food and saturation at a glance: the saturation and what the food in your hand would restore, drawn over the food
bar, and a food's values on its tooltip. A port of [AppleSkin](https://github.com/squeek502/AppleSkin) by
squeek502 for Horizon (Minecraft 26.3 in Rust), built on the mod API alone as a WebAssembly mod (`appleskin.hmod`).
It is the Craftorio fork of Zeropainter2386's mod-API port of soufied's port.

Unofficial: not made or supported by the original authors or the Horizon team.

![The held food preview: a golden apple's hunger, saturation and health](docs/images/hud.png)

![A food's values on its tooltip, in a chest](docs/images/tooltip.png)

## What it does

- **Saturation icons**: yellow outlines over the food icons show your saturation.
- **Held food preview**: hold a food. What it would add blinks on the food bar, and the health it would heal blinks on
  the hearts (Fade, Pulse or both). The heal counts natural regeneration and the regeneration of the food's effects
  (a golden apple). It hides while you have poison, wither or regeneration.
- **Rotten food**: a food with a harmful effect (rotten flesh, a spider eye) shows green food icons.
- **Food tooltip**: a food's tooltip shows the hunger it restores and its saturation as icons. Past a full bar it
  shows one icon and "×N".
- **On a mount**: the mount's hearts take the food row's place, and the food overlays are hidden.
- **F3**: the entry `appleskin:food_stats` shows `hunger: 20, sat: 5.00`. Switch it on in the F3 options (F3+F6).

![Rotten flesh in hand](docs/images/rotten.png)

## Settings (Options > Mods > AppleSkin)

| Setting | Default | What it does |
|---|---|---|
| Saturation Icons | on | The saturation outlines over the food icons |
| Exhaustion Strip | on | A thin strip over the food bar that fills as you get hungry (see Limits) |
| Held Food Preview | on | The preview of the held food on the food bar and the hearts |
| Food Tooltip | on | The hunger and saturation icons on a food's tooltip |
| Preview Animation | Fade + Pulse | How the preview blinks: Fade, Pulse or both |

The setting names are in English, Russian and Ukrainian, and in the 19 other languages of the original AppleSkin.

## Limits

- The exhaustion strip stays hidden, and the F3 line has no exhaustion: on a server the client's exhaustion is not
  the real value.
- The heal estimate assumes natural regeneration is on and the game isn't on peaceful (a client can't read those
  through the mod API).
- A food with a changed food component (a server's custom food) shows its default values.

## Install

The Craftorio launcher installs it with the Horizon client. By hand: put `appleskin.hmod` into the game's
`horizon-mods/` folder and add the line `mod.appleskin:true` to `horizon-mods.txt`. A WebAssembly mod needs no
build step and runs on every system. The mod's code runs on the client; a server with it lets in only players with
the same version.

**Which Horizon.** Each GitHub release is built for one commit of upstream Horizon
([horizon-rust/horizon](https://github.com/horizon-rust/horizon), branch `main`). The release notes name the commit
and its date: "Built for Horizon 7fc2a3d3f2b (upstream main, 2026-12-09)". A newer Horizon may refuse the file; then
take a newer release, or build the mod yourself (below).

## Building from source

The mod builds against a Horizon checkout beside this one (`../horizon`). `scripts/ci-sources.sh` fetches upstream
Horizon there at the commit in `HORIZON_UPSTREAM_COMMIT`, as the release workflow does. Then `make check` runs the
checks (line limit, fmt, clippy, tests) and `make wasm OUT=<folder>` builds `appleskin.hmod`. A tag `v<version>`
builds it on GitHub (`.github/workflows/release.yml`). `HORIZON_COMMIT` is Craftorio's own Horizon build, which its
server uses. See [AGENTS.md](AGENTS.md).

## Licence and credits

MIT ([LICENSE](LICENSE)); AppleSkin itself is released under the Unlicense. See [NOTICE.md](NOTICE.md).

- **AppleSkin** by squeek502 and contributors (Unlicense), with its translations.
- **Horizon port 0.1.3**: soufied (github.com/soufied/AppleSkin-Horizon, MIT).
- **Mod API rewrite 0.2.0**: Zeropainter2386.
- **AppleSkin-WASM** by Iuaititi and Jorungandr (MIT): the ways of the tooltip, the mount check, the F3 entry, the
  rotten foods and the whole-pixel anchors.
- **WebAssembly port 0.3.0** and the food tooltip: Craftorio.

See [CHANGELOG.md](CHANGELOG.md) for the versions.
