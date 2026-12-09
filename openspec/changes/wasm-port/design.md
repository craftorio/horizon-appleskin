# Design

## D1. Side

Horizon allows `side = "client"`. Our tooling does not: craftorio-launcher's `scripts/horizon-release.sh` wants
`both` for every `[[wasm]]` mod with no side in `mods.toml`, and horizon-server's `deploy.sh` installs every such
mod on the server too. A third kind ("client only") would need changes in `horizon-mods-list.py`,
`horizon-release.sh` and `deploy.sh`. Held Lights is in the same case and is `both`. So AppleSkin stays `both`: the
server loads it and does nothing with it, and the join check keeps the client and the server on one version.

## D2. Time

`wasm32-unknown-unknown` has no system clock: `SystemTime::now` and `Instant::now` panic. The fade and the tooltip's
freshness use `ClientHost::millis` (the game's own clock).

## D3. Tooltip

`render_tooltip_gather_components` adds a `TooltipImage` from `ItemPart(minecraft:structure_void)`, as wide and high
as the icon rows. The structure void has no tooltip part, so the image draws nothing; it only reserves the room.
`render_tooltip_pre` finds the marker, works out the box as the engine does, and keeps the rows' place.
`screen_render_post` draws the icons there. The engine draws the images after all text lines, so the rows are at the
bottom of the tooltip.

## D4. Riding

The engine fires `gui_layer_pre` for `minecraft:vehicle_health` only while the player rides a mount with hearts,
before `minecraft:player_health` in the same frame, and `minecraft:hotbar` before both. The hotbar clears a flag,
the vehicle layer sets it, and the food overlays skip a frame with the flag set. A boat has no hearts, so the food
row and the overlays stay, as in vanilla.

## D5. Rotten food

A food is rotten when one of its consume effects (`minecraft:consumable`, `on_consume_effects` of type
`apply_effects`) is in the harmful category (`EffectKey::category`). Its food icons, on the HUD preview and on the
tooltip, use a green palette over the same pixel grid.
