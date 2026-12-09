//! The effects a food gives when eaten (`minecraft:consumable`, `on_consume_effects` of type `apply_effects`): the
//! health its regeneration heals, and whether one of them is harmful (a "rotten" food, as rotten flesh). After the
//! original's `FoodHelper` and iuaiti's AppleSkin-WASM (MIT).
use crate::food::{number, text};
use crate::runtime as aps;
use mod_api::{ClientHost, EffectCategory, Tag};

#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    /// The full id, `minecraft:hunger`.
    pub id: String,
    /// In ticks.
    pub duration: i32,
    /// 0 is level I.
    pub amplifier: i32,
}

const REGENERATION: &str = "minecraft:regeneration";

/// `regeneration` is `minecraft:regeneration`.
fn full_id(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

fn effect(tag: &Tag) -> Option<Effect> {
    Some(Effect {
        id: full_id(&text(tag.get("id"))?),
        duration: number(tag.get("duration")).unwrap_or(0.0) as i32,
        amplifier: number(tag.get("amplifier")).unwrap_or(0.0) as i32,
    })
}

/// The effects of every `apply_effects` entry of a `minecraft:consumable` component. An entry with no type but
/// with effects counts too.
pub fn parse(consumable: &Tag) -> Vec<Effect> {
    let Some(Tag::List(entries)) = consumable.get("on_consume_effects") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries {
        let applies = match text(entry.get("type")) {
            Some(kind) => full_id(&kind) == "minecraft:apply_effects",
            None => entry.get("effects").is_some(),
        };
        match entry.get("effects") {
            Some(Tag::List(list)) if applies => out.extend(list.iter().filter_map(effect)),
            Some(single) if applies => out.extend(effect(single)),
            _ => {}
        }
    }
    out
}

/// The health the regeneration effects heal over their time.
pub fn regeneration_heal(effects: &[Effect]) -> f32 {
    effects
        .iter()
        .filter(|e| e.id == REGENERATION && e.duration > 0)
        .map(|e| aps::regeneration_heal(e.duration, e.amplifier))
        .sum()
}

/// Whether one of `categories` is harmful: such a food shows rotten icons.
pub fn rotten(categories: impl IntoIterator<Item = Option<EffectCategory>>) -> bool {
    categories.into_iter().any(|c| c == Some(EffectCategory::Harmful))
}

/// The effects of the stack's item, from its default `minecraft:consumable`.
pub fn of(host: &dyn ClientHost, stack: &mod_api::ItemStack) -> Vec<Effect> {
    host.item_default_component(stack.item(), "minecraft:consumable")
        .map(|c| parse(&c))
        .unwrap_or_default()
}

/// Whether one of the effects is harmful, by the game's effect registry.
pub fn rotten_in(host: &dyn ClientHost, effects: &[Effect]) -> bool {
    rotten(
        effects
            .iter()
            .map(|e| host.effect_key(&e.id).and_then(|k| k.category(host))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compound(fields: Vec<(&str, Tag)>) -> Tag {
        Tag::compound(fields)
    }

    fn string(s: &str) -> Tag {
        Tag::String(s.into())
    }

    fn effect_tag(id: &str, duration: i32, amplifier: i32) -> Tag {
        compound(vec![
            ("id", string(id)),
            ("duration", Tag::Int(duration)),
            ("amplifier", Tag::Byte(amplifier as i8)),
        ])
    }

    fn consumable(entries: Vec<Tag>) -> Tag {
        compound(vec![("on_consume_effects", Tag::List(entries))])
    }

    #[test]
    fn apply_effects_entries_give_their_effects() {
        let tag = consumable(vec![
            compound(vec![
                ("type", string("minecraft:apply_effects")),
                (
                    "effects",
                    Tag::List(vec![
                        effect_tag("minecraft:regeneration", 100, 1),
                        effect_tag("absorption", 2400, 0),
                    ]),
                ),
            ]),
            compound(vec![("type", string("minecraft:clear_all_effects"))]),
        ]);
        let effects = parse(&tag);
        assert_eq!(effects.len(), 2);
        assert_eq!(effects[1].id, "minecraft:absorption");
        assert_eq!(
            effects[0],
            Effect {
                id: REGENERATION.to_owned(),
                duration: 100,
                amplifier: 1
            }
        );
    }

    #[test]
    fn other_entries_and_no_component_give_nothing() {
        let teleport = consumable(vec![compound(vec![
            ("type", string("minecraft:teleport_randomly")),
            ("effects", Tag::List(vec![effect_tag("minecraft:hunger", 600, 0)])),
        ])]);
        assert!(parse(&teleport).is_empty());
        assert!(parse(&compound(vec![])).is_empty());
    }

    #[test]
    fn regeneration_heals_by_its_level() {
        // A golden apple: Regeneration II for 5 s heals 4; an enchanted one: II for 20 s heals 16.
        let golden = [Effect {
            id: REGENERATION.to_owned(),
            duration: 100,
            amplifier: 1,
        }];
        assert_eq!(regeneration_heal(&golden), 4.0);
        let enchanted = [Effect {
            id: REGENERATION.to_owned(),
            duration: 400,
            amplifier: 1,
        }];
        assert_eq!(regeneration_heal(&enchanted), 16.0);
        let hunger = [Effect {
            id: "minecraft:hunger".to_owned(),
            duration: 600,
            amplifier: 0,
        }];
        assert_eq!(regeneration_heal(&hunger), 0.0);
    }

    #[test]
    fn a_harmful_effect_makes_a_food_rotten() {
        assert!(rotten([
            Some(EffectCategory::Beneficial),
            Some(EffectCategory::Harmful)
        ]));
        assert!(!rotten([Some(EffectCategory::Beneficial), None]));
        assert!(!rotten([]));
    }
}
