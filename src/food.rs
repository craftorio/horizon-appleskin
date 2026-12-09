//! What the HUD and the tooltip need to know: the player's hunger and health, and the values of a food item, read
//! through the mod API (`local_player().food()`, `living().health()`, `item_default_component`).
use mod_api::{ClientHost, Hand, ItemStack, Tag};

#[derive(Clone, Copy, Debug)]
pub struct Hunger {
    pub food: i32,
    pub saturation: f32,
    pub exhaustion: f32,
    /// The client knows the exhaustion: vanilla never sends it, so on a server it reads 0 and the
    /// strip stays hidden rather than showing a wrong value.
    pub exhaustion_visible: bool,
    pub health: f32,
    /// The held food's nutrition and the saturation it adds.
    pub held: Option<(u32, f32)>,
    /// The held food's regeneration effect: duration, amplifier.
    pub held_regeneration: Option<(i32, i32)>,
    pub regeneration_blocked: bool,
}

pub fn number(tag: Option<&Tag>) -> Option<f32> {
    match tag? {
        Tag::Byte(v) => Some(f32::from(*v)),
        Tag::Short(v) => Some(f32::from(*v)),
        Tag::Int(v) => Some(*v as f32),
        Tag::Long(v) => Some(*v as f32),
        Tag::Float(bits) => Some(f32::from_bits(*bits)),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
        _ => None,
    }
}

pub fn text(tag: Option<&Tag>) -> Option<String> {
    match tag? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// `minecraft:food` of the stack's item: nutrition and saturation.
pub fn food_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<(u32, f32)> {
    let food = host.item_default_component(stack.item(), "minecraft:food")?;
    let nutrition = number(food.get("nutrition")).unwrap_or(0.0).max(0.0) as u32;
    let saturation = number(food.get("saturation")).unwrap_or(0.0);
    Some((nutrition, saturation))
}

/// The regeneration a food applies when eaten (`minecraft:consumable`, `apply_effects`), such as
/// a golden apple's.
fn regeneration_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<(i32, i32)> {
    let consumable = host.item_default_component(stack.item(), "minecraft:consumable")?;
    let Some(Tag::List(effects)) = consumable.get("on_consume_effects") else {
        return None;
    };
    effects.iter().find_map(|effect| {
        let Some(Tag::List(list)) = effect.get("effects") else {
            return None;
        };
        list.iter().find_map(|e| {
            let id = text(e.get("id"))?;
            (id == "minecraft:regeneration" || id == "regeneration").then(|| {
                let duration = number(e.get("duration")).unwrap_or(1.0) as i32;
                let amplifier = number(e.get("amplifier")).unwrap_or(0.0) as i32;
                (duration, amplifier)
            })
        })
    })
}

pub fn hunger(host: &dyn ClientHost) -> Option<Hunger> {
    let player = host.local_player()?;
    if player.is_creative(host).unwrap_or(false) || player.is_spectator(host).unwrap_or(false) {
        return None;
    }
    let food = player.food(host)?;
    let living = host.living(player.entity())?;
    let health = living.health(host)?;
    // The food in the main hand, else the off hand, as AppleSkin looks.
    let held = [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|hand| living.hand_item(host, hand))
        .find_map(|stack| food_of(host, &stack).map(|f| (f, regeneration_of(host, &stack))));
    let blocked = living.effects(host).unwrap_or_default().iter().any(|e| {
        let id = e.id.id(host);
        ["poison", "wither", "regeneration"]
            .iter()
            .any(|b| id == *b || id == format!("minecraft:{b}"))
    });
    Some(Hunger {
        food: food.level,
        saturation: food.saturation,
        exhaustion: food.exhaustion,
        // Craftorio: on our server the client's exhaustion is stale (it fills and never drops), so the
        // strip is never shown.
        exhaustion_visible: false,
        health,
        held: held.map(|(f, _)| f),
        held_regeneration: held.and_then(|(_, r)| r),
        regeneration_blocked: blocked,
    })
}

/// The F3 entry's id (`register_debug_entries`).
pub const DEBUG_ENTRY: &str = "appleskin:food_stats";

/// The F3 line, as the original's `DebugInfoHudEntry` without the exhaustion: on our server the client's
/// exhaustion is stale, as for the strip.
pub fn debug_line(food: i32, saturation: f32) -> String {
    format!("hunger: {food}, sat: {saturation:.2}")
}

/// `debug_entry_lines`: the player's hunger and saturation.
pub fn debug_lines(host: &dyn ClientHost, lines: &mut Vec<String>) {
    if let Some(food) = host.local_player().and_then(|p| p.food(host)) {
        lines.push(debug_line(food.level, food.saturation));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_debug_line_has_the_hunger_and_two_decimals_of_saturation() {
        assert_eq!(debug_line(20, 5.0), "hunger: 20, sat: 5.00");
        assert_eq!(debug_line(7, 1.234), "hunger: 7, sat: 1.23");
    }
}
