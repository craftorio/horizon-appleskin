//! The food tooltip: what a food item restores, as icons on its tooltip (Java AppleSkin's
//! `TooltipOverlayHandler`).
//!
//! The mod API has no hook that draws inside a tooltip for an item the mod does not own
//! (`tooltip_component_draw` runs only for an item's own part). So the tooltip is made in three
//! steps (the way of iuaiti's AppleSkin-WASM, MIT):
//! 1. `render_tooltip_gather_components` adds an image of a marker item with no tooltip part. It
//!    draws nothing, but the box keeps its room.
//! 2. `render_tooltip_pre` finds the marker in the laid-out tooltip, works out where the engine
//!    puts the box (the same arithmetic as the engine's own layout) and remembers the rows.
//! 3. `screen_render_post` draws the icons in that room, after the screen and its tooltips.
use crate::effects;
use crate::hud::{sprite, sprite_in};
use crate::{icons, runtime as aps};
use mod_api::{
    ClientHost, DrawContext, Identifier, ItemKey, ItemStack, TooltipElement, TooltipImage, TooltipImageSource,
};
use std::sync::Mutex;

/// The most icons in a row (a full bar); more show as one icon and "×N".
const MAX_ICONS: usize = 10;
/// A digit's width in the game font, with its gap, in GUI pixels.
const CHAR: f32 = 6.0;
/// The gap between the icon and the "×N" text.
const GAP: f32 = 2.0;
/// A line's height in a tooltip, in GUI pixels.
const LINE: f32 = 10.0;
/// A remembered tooltip older than this was not followed by a screen draw: it is dropped.
const FRESH_MS: u64 = 250;

/// What a food shows: the hunger it restores in half icons and its saturation, each only when it
/// is above zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub hunger: Option<i32>,
    pub saturation: Option<f32>,
}

impl Plan {
    pub fn of(nutrition: u32, saturation: f32) -> Option<Self> {
        let hunger = (nutrition > 0).then(|| i32::try_from(nutrition).unwrap_or(i32::MAX));
        let saturation = (saturation > 0.0).then_some(saturation);
        (hunger.is_some() || saturation.is_some()).then_some(Self { hunger, saturation })
    }

    /// The icon rows, top to bottom.
    pub fn rows(self) -> Vec<Row> {
        let mut rows = Vec::new();
        rows.extend(self.hunger.map(Row::Hunger));
        rows.extend(self.saturation.map(Row::Saturation));
        rows
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Row {
    /// Hunger in half icons.
    Hunger(i32),
    Saturation(f32),
}

impl Row {
    fn icons(self) -> usize {
        match self {
            Row::Hunger(half) => ((half + 1) / 2) as usize,
            Row::Saturation(s) => (s / 2.0).ceil() as usize,
        }
    }

    /// "×N" when the row has more icons than a full bar, N in icons (one decimal at most).
    pub fn label(self) -> Option<String> {
        if self.icons() <= MAX_ICONS {
            return None;
        }
        let icons = match self {
            Row::Hunger(half) => half as f32 / 2.0,
            Row::Saturation(s) => s / 2.0,
        };
        let n = format!("{:.1}", icons);
        Some(format!("×{}", n.trim_end_matches(".0")))
    }

    /// The row's width in GUI pixels.
    pub fn width(self) -> f32 {
        if let Some(label) = self.label() {
            return aps::ICON + GAP + CHAR * label.chars().count() as f32;
        }
        match self.icons() {
            0 => 0.0,
            n => aps::ICON_STEP * (n - 1) as f32 + aps::ICON,
        }
    }
}

/// The size of the image that holds `rows`: as wide as the widest row, a line for each row.
pub fn image_size(rows: &[Row]) -> [f32; 2] {
    let width = rows.iter().map(|r| r.width()).fold(1.0_f32, f32::max);
    [width.ceil(), LINE * rows.len() as f32]
}

/// The height and top of each element, and the box's size, as the engine lays out a tooltip:
/// 10 pixels a line, 2 more after the first, the box as wide as its widest element.
pub fn layout(sizes: &[[f32; 2]]) -> ([f32; 2], Vec<f32>) {
    let mut height = if sizes.len() > 1 { 0.0 } else { -2.0 };
    let (mut width, mut top) = (0.0_f32, 0.0);
    let mut offsets = Vec::new();
    for (i, size) in sizes.iter().enumerate() {
        offsets.push(top);
        width = width.max(size[0]);
        height += size[1];
        top += size[1] + if i == 0 { 2.0 } else { 0.0 };
    }
    ([width, height], offsets)
}

/// The box's top left for a tooltip hanging from `at`: right of the cursor, flipped to the left
/// and kept on screen, as the engine's positioner does.
pub fn position((x, y): (f32, f32), (sw, sh): (f32, f32), (w, h): (f32, f32)) -> (f32, f32) {
    let mut x = (x + 12.0).round();
    let mut y = (y - 12.0).round();
    if x + w > sw - 4.0 {
        x = (x - 28.0 - w).max(4.0);
    }
    if x + w > sw - 4.0 {
        x = (sw - w - 4.0).max(4.0);
    }
    if y + h + 3.0 > sh {
        y = sh - h - 3.0;
    }
    y = y.max(4.0);
    (x.round(), y.round())
}

/// A tooltip noticed in `render_tooltip_pre`, drawn in `screen_render_post`.
struct Pending {
    at: (f32, f32),
    screen: (f32, f32),
    size: (f32, f32),
    /// Each row with its top from the box's top.
    rows: Vec<(Row, f32)>,
    /// The food has a harmful effect: rotten food icons.
    rotten: bool,
    /// When it was noted, on the game's clock (`ClientHost::millis`).
    seen: u64,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn pending() -> std::sync::MutexGuard<'static, Option<Pending>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

/// The plan of the stack's item, when it is food.
fn plan_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<Plan> {
    let (nutrition, saturation) = crate::food::food_of(host, stack)?;
    Plan::of(nutrition, saturation)
}

/// The item whose image only reserves the room: the structure void has no tooltip part, so its image draws nothing.
const MARKER: &str = "minecraft:structure_void";

static MARKER_KEY: Mutex<Option<ItemKey>> = Mutex::new(None);

fn marker(host: &dyn ClientHost) -> Option<ItemKey> {
    let mut key = MARKER_KEY.lock().unwrap_or_else(|e| e.into_inner());
    if key.is_none() {
        *key = Identifier::parse(MARKER).ok().and_then(|id| host.item_key(&id));
    }
    *key
}

fn is_marker(element: &TooltipElement, marker: ItemKey) -> bool {
    matches!(element, TooltipElement::Image(TooltipImage { source: TooltipImageSource::ItemPart(stack), .. })
        if stack.item() == marker)
}

/// `render_tooltip_gather_components`: an empty image at the end of a food's tooltip, as large as its icon rows.
pub fn gather(host: &dyn ClientHost, stack: &ItemStack, elements: &mut Vec<TooltipElement>) {
    if !host.on(aps::ID) || !crate::options(host).tooltip {
        return;
    }
    let (Some(plan), Some(marker)) = (plan_of(host, stack), marker(host)) else {
        return;
    };
    elements.push(TooltipElement::Image(TooltipImage {
        source: TooltipImageSource::ItemPart(ItemStack::of(marker)),
        size: image_size(&plan.rows()),
    }));
}

/// `render_tooltip_pre`: remember where the image of a food's tooltip is.
pub fn note(
    host: &dyn ClientHost,
    stack: Option<&ItemStack>,
    elements: &[TooltipElement],
    at: (f32, f32),
    screen: (f32, f32),
) {
    let found = stack
        .filter(|_| host.on(aps::ID) && crate::options(host).tooltip)
        .and_then(|s| Some((plan_of(host, s)?, s)))
        .and_then(|(plan, s)| {
            let marker = marker(host)?;
            let index = elements.iter().position(|e| is_marker(e, marker))?;
            let rotten = effects::rotten_in(host, &effects::of(host, s));
            Some((plan.rows(), index, rotten))
        });
    let Some((rows, index, rotten)) = found else {
        *pending() = None;
        return;
    };
    let sizes: Vec<[f32; 2]> = elements
        .iter()
        .map(|e| match e {
            TooltipElement::Text(t, _) => [host.text_width(t).unwrap_or(0) as f32, LINE],
            TooltipElement::Image(i) => i.size,
        })
        .collect();
    let (size, offsets) = layout(&sizes);
    let top = offsets.get(index).copied().unwrap_or(0.0);
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(i, row)| (row, top + LINE * i as f32))
        .collect();
    *pending() = Some(Pending {
        at,
        screen,
        size: (size[0].ceil(), size[1].ceil()),
        rows,
        rotten,
        seen: host.millis(),
    });
}

/// `screen_render_post`: draw the icons of the tooltip noted this frame. `mouse` is the cursor in
/// GUI pixels: the engine's tooltip point is the cursor cut to whole pixels.
pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
    let now = host.millis();
    let Some(p) = pending().take().filter(|p| now.saturating_sub(p.seen) < FRESH_MS) else {
        return;
    };
    let at = if (mouse[0] - p.at.0).abs() < 1.0 && (mouse[1] - p.at.1).abs() < 1.0 {
        (mouse[0], mouse[1])
    } else {
        p.at
    };
    let (x, y) = position(at, p.screen, p.size);
    for (row, top) in p.rows {
        icons_row(draw, row, (x, y + top), icons::food_palette(p.rotten));
    }
}

fn icons_row(draw: &mut dyn DrawContext, row: Row, (x, y): (f32, f32), food: &[u32; icons::COLORS]) {
    let look = (1.0, 1.0);
    if let Some(label) = row.label() {
        match row {
            Row::Hunger(_) => sprite_in(draw, (x, y), icons::FOOD, false, look, food),
            Row::Saturation(_) => sprite(draw, x, y, icons::SATURATION[3], false, look),
        }
        draw.text(&label, [x + aps::ICON + GAP, y + 1.0], 0xFFFF_FFFF, true);
        return;
    }
    match row {
        Row::Hunger(half) => {
            for (i, half_icon) in aps::food_icons(0, half) {
                let at = x + aps::ICON_STEP * i as f32;
                sprite_in(draw, (at, y), icons::FOOD, half_icon, look, food);
            }
        }
        Row::Saturation(s) => {
            for (i, frame) in aps::saturation_icons(s) {
                let at = x + aps::ICON_STEP * i as f32;
                sprite(draw, at, y, icons::SATURATION[frame], false, look);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_needs_hunger_or_saturation() {
        assert_eq!(Plan::of(0, 0.0), None);
        assert_eq!(
            Plan::of(5, 6.0),
            Some(Plan {
                hunger: Some(5),
                saturation: Some(6.0)
            })
        );
        let only_saturation = Plan::of(0, 2.0).unwrap();
        assert_eq!(only_saturation.rows(), vec![Row::Saturation(2.0)]);
    }

    #[test]
    fn more_than_a_full_bar_shows_one_icon_and_a_count() {
        let plan = Plan::of(32, 25.0).unwrap();
        assert_eq!(plan.hunger, Some(32));
        assert_eq!(Row::Hunger(32).label().as_deref(), Some("×16"));
        assert_eq!(Row::Hunger(31).label().as_deref(), Some("×15.5"));
        assert_eq!(Row::Saturation(25.0).label().as_deref(), Some("×12.5"));
        assert_eq!(Row::Hunger(20).label(), None);
        assert!(Row::Hunger(32).width() < Row::Hunger(20).width());
    }

    #[test]
    fn rows_are_hunger_then_saturation() {
        let rows = Plan::of(5, 6.0).unwrap().rows();
        assert_eq!(rows, vec![Row::Hunger(5), Row::Saturation(6.0)]);
    }

    #[test]
    fn a_row_is_as_wide_as_its_icons() {
        // 5 half icons: 2 whole and 1 half, 3 icons.
        assert_eq!(Row::Hunger(5).width(), 8.0 * 2.0 + 9.0);
        assert_eq!(Row::Hunger(20).width(), 8.0 * 9.0 + 9.0);
        // Saturation 6 is 3 icons; 0.5 still shows one.
        assert_eq!(Row::Saturation(6.0).width(), 25.0);
        assert_eq!(Row::Saturation(0.5).width(), 9.0);
        assert_eq!(Row::Hunger(0).width(), 0.0);
    }

    #[test]
    fn the_image_holds_every_row() {
        assert_eq!(image_size(&[Row::Hunger(5), Row::Saturation(6.0)]), [25.0, 20.0]);
        assert_eq!(image_size(&[Row::Saturation(0.5)]), [9.0, 10.0]);
        // A row with a count is as wide as its icon and its text.
        assert_eq!(image_size(&[Row::Hunger(32)]), [9.0 + 2.0 + 18.0, 10.0]);
    }

    #[test]
    fn layout_gives_two_extra_pixels_after_the_name() {
        let (size, tops) = layout(&[[50.0, 10.0], [30.0, 10.0], [70.0, 10.0]]);
        assert_eq!(tops, vec![0.0, 12.0, 22.0]);
        assert_eq!(size, [70.0, 30.0]);
        let (alone, _) = layout(&[[20.0, 10.0]]);
        assert_eq!(alone, [20.0, 8.0]);
    }

    #[test]
    fn position_follows_the_engine() {
        assert_eq!(position((10.3, 20.7), (640.0, 360.0), (100.0, 20.0)), (22.0, 9.0));
        // Flips to the left at the right edge.
        assert_eq!(position((600.0, 50.0), (640.0, 360.0), (100.0, 20.0)).0, 484.0);
        // Never under 4 pixels from the left; keeps the box above the bottom edge.
        assert_eq!(position((50.0, 50.0), (100.0, 100.0), (120.0, 20.0)), (4.0, 38.0));
        assert_eq!(position((50.0, 5.0), (640.0, 360.0), (100.0, 20.0)).1, 4.0);
    }
}
