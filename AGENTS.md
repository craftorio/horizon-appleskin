# AGENTS.md

AppleSkin (`appleskin`): a Horizon mod. Horizon is Minecraft 26.3 rewritten in Rust (our fork: `craftorio/horizon`);
this mod is Rust built to WebAssembly (`.hmod`). It draws the saturation and the held food's value over the food
bar, and a food's values on its tooltip. All its code runs on the client; the server loads it (`side = "both"`) and
does nothing with it. A port of squeek502's AppleSkin (Unlicense) through soufied's and Zeropainter2386's Horizon
ports (MIT); some code comes from iuaiti's AppleSkin-WASM (MIT). See `NOTICE.md`.

## Layout

No Rust file is longer than 400 lines (`scripts/max-lines.sh`, part of `make check`). Split a longer one into
modules.

- `src/lib.rs`: the settings and the hooks. The hooks only call the modules.
- `src/food.rs`: the hunger, the health and a food's values, read through the API.
- `src/hud.rs`: the overlay over the food and health rows.
- `src/tooltip.rs`: the food's values on its tooltip.
- `src/runtime.rs`, `src/icons.rs`: soufied's logic and 9x9 pixel icons; `src/runtime_tests.rs` tests them.
- `assets/appleskin/lang/`: the setting names. en, ru and uk are ours; the others come from the original AppleSkin.
- `horizon-mod.toml`: the manifest. `version` is compared at join: a Horizon server lets in only clients with
  exactly its mods and versions, so bump it with every change and ship client and server together.

## Building and shipping

The mod API is the path `../horizon/crates/horizon-mod-api`: a `craftorio/horizon` checkout beside this one, at the
commit the shipped game is built from (`HORIZON_COMMIT`). The WebAssembly build is done by craftorio-launcher's
`make horizon-mods` (`scripts/horizon-mods.sh`): it copies this folder into `<horizon>/target/craftorio-mods/`,
builds it there and puts `horizon-mods/appleskin.hmod` into the Horizon client of the bundles repository. The server
gets the same `.hmod`. horizon-server's `mods.toml` lists the mod as `[[wasm]]`.

A WebAssembly mod has no system clock (`SystemTime::now` and `Instant::now` panic): use `ClientHost::millis`.

A release is a tag: bump `version` in `horizon-mod.toml` and `Cargo.toml`, commit, tag `v<version>` and push the
tag. `.github/workflows/release.yml` checks the tag against the manifest, runs the checks, builds against the plain
upstream Horizon commit in `HORIZON_UPSTREAM_COMMIT` (github.com/horizon-rust/horizon, fetched by
`scripts/ci-sources.sh`) and puts `appleskin.hmod` on the tag's release. The releases are for the community, and
upstream refuses a package that calls our fork's own functions (the owner, 2026-12-10): use no fork-only call.
`HORIZON_COMMIT` stays the pin of our fork, for our own server's build. `.github/workflows/upstream-watch.yml` builds against the newest upstream main every 3 days and fails when it breaks (`scripts/ci-upstream-report.sh` writes the verdict); it never moves the pin.

## Rules

- All documentation is in Simplified English (in the spirit of ASD-STE100): `AGENTS.md`, `README.md`, doc
  comments and comments in code, commit messages. Short sentences, one idea in each. Common words, and one word
  for one thing. Active voice. No idioms.
- Checks before finishing: `make check` (= `scripts/max-lines.sh`, `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`). `make hooks` once per clone: `pre-commit` runs them,
  `commit-msg` rejects a `Co-authored-by` trailer.
- Commit only when asked. Never add `Co-Authored-By` (or any other AI attribution line) to commit messages.
- The licence is MIT, as the ports it comes from. Credit any code or art taken from elsewhere in `NOTICE.md`.
- The exhaustion strip stays hidden: on our server the client's value is stale (the owner, 2026-12-07).
- Look up the mod API in the checkout, not from memory: hook declarations in
  `../horizon/crates/horizon-mod-vocab/src/hooks/`, host methods in `.../src/host/`.

## Work by OpenSpec

Make changes through [OpenSpec](https://github.com/Fission-AI/OpenSpec) where you can (the owner's rule,
2026-11-27): a change of behaviour starts as an OpenSpec change in `openspec/changes/<change-id>/`; do the work by
its tasks and tick each one; archive it when it is shipped; `openspec validate --strict` before a commit of a
change. A small fix needs no change.

## Agents

`.claude/agents/` has the agents `researcher` (Sonnet), `spec-writer` and `coder` (Opus). They follow
`../craftorio-launcher/docs/agent-rules.md`; craftorio-launcher's `scripts/agents-sync.sh` keeps them the same everywhere.
