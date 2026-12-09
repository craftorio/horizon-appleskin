## ADDED Requirements

### Requirement: AppleSkin is a WebAssembly mod

The mod SHALL be built to WebAssembly with the mod id `appleskin`, and SHALL have no `[native]` table.

#### Scenario: A player installs the pack

- **WHEN** the launcher ships the client's mods
- **THEN** `appleskin.hmod` is one of the WebAssembly mods, and the native client has no AppleSkin

### Requirement: The food tooltip reserves its room

The food tooltip SHALL reserve the room of its icon rows with a tooltip image, not with blank text lines.

#### Scenario: A food in a chest

- **WHEN** the player hovers a food in a chest
- **THEN** the tooltip ends with the hunger and saturation rows, and has no blank lines

### Requirement: No food overlays on a mount

The mod SHALL NOT draw the saturation or the held food preview while the player rides a mount with hearts.

#### Scenario: Riding a horse with bread in hand

- **WHEN** the player rides a horse and holds bread
- **THEN** the mount's hearts show and the mod draws nothing over them

### Requirement: An F3 line

The mod SHALL register the F3 debug entry `appleskin:food_stats` with the hunger and the saturation.

#### Scenario: F3 with the entry on

- **WHEN** the entry is on and the player opens F3
- **THEN** a line "hunger: 20, sat: 5.00" shows

### Requirement: Rotten food icons

A food with a harmful consume effect SHALL show rotten food icons on the HUD preview and on its tooltip.

#### Scenario: Rotten flesh in hand

- **WHEN** the player holds rotten flesh
- **THEN** the preview's food icons are green

### Requirement: Whole-pixel anchors

The HUD anchors SHALL be whole GUI pixels, the centre being `width / 2` cut to an integer.

#### Scenario: An odd GUI width

- **WHEN** the GUI is 427 pixels wide
- **THEN** the food row's right edge is at 213 + 91 = 304
