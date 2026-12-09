# Tasks: wasm-port

The plan is the brief of 2026-12-09 (the owner approved "move it to wasm" and the improvements). One commit for
each task of section 2. `make check` before each commit. Game checks in a scratch home in `../horizon-work/`, shots
in `../horizon-work/screenshots/179-appleskin-wasm/`.

## 1. Port to wasm

- [x] 1.1 Repository like our other wasm mods: `Makefile`, `scripts/max-lines.sh`, `.githooks`, `rustfmt.toml`,
      `AGENTS.md`, `.github/workflows/release.yml`; no `[native]` table; no `SystemTime`/`Instant` (design D2).
      Check: `make check`; the wasm build of `make horizon-mods` makes `appleskin.hmod`.
- [x] 1.2 horizon-server `mods.toml`: `appleskin` from `[[native]]` to `[[wasm]]`. Check:
      `horizon-mods-list.py ... wasm-client` lists it, `native-client` does not.

## 2. Features

- [x] 2.1 Tooltip room from a tooltip image (design D3). Unit tests of the size.
- [x] 2.2 No food overlays on a mount (design D4). Unit test of the flag.
- [x] 2.3 F3 entry `appleskin:food_stats`. Unit test of the line.
- [ ] 2.4 Rotten icons and the consume effects in the health preview (design D5). Unit tests of the effect parse
      and the rotten palette.
- [ ] 2.5 Whole-pixel anchors. Unit test with an odd width.
- [ ] 2.6 Translations from the original AppleSkin for our keys; credits in `NOTICE.md`.

## 3. Checks

- [ ] 3.1 `make check` passes.
- [ ] 3.2 In game (offscreen, scratch home, the wasm mods, CUI and Jade): no "Mods are missing"; the HUD with bread
      and rotten flesh; the tooltip in the inventory and in a chest; riding a horse; the F3 line.

## 4. Finish

- [ ] 4.1 README (features, settings, screenshots in `docs/images`), CHANGELOG, version 0.3.0.
- [ ] 4.2 Push the branch `horizon`. No release. Stop the game and clean up.
