#[allow(dead_code)]
pub const ID: &str = "appleskin";
#[allow(dead_code)]
pub const NAME: &str = "AppleSkin";
#[allow(dead_code)]
pub const VERSION: &str = "0.1.3";
#[allow(dead_code)]
pub const DESCRIPTION: &str = "Saturation, exhaustion and the food in your hand, drawn over the food bar as the original AppleSkin does.";

pub const MAX_FOOD: i32 = 20;
pub const MAX_HEALTH: f32 = 20.0;
pub const MAX_EXHAUSTION: f32 = 4.0;
pub const REGEN_EXHAUSTION: f32 = 6.0;

pub const FOOD_RIGHT: f32 = 91.0;
pub const FOOD_ROW_BOTTOM: f32 = 39.0;
pub const ICON: f32 = 9.0;
pub const ICON_STEP: f32 = 8.0;
pub const ICON_HALF_COLS: usize = 4;

pub const STRIP_WIDTH: usize = 81;
pub const STRIP_HEIGHT: usize = 9;
// Craftorio: about the old checkerboard's mean darkness, now on every pixel.
pub const STRIP_COLOR: u32 = 0x4828_2828;

pub const PREVIEW_DIM: f32 = 0.7;
pub const CEILING_ALPHA: f32 = 0.35;
pub const FADE_MS: f32 = 300.0;
pub const PULSE_MS: u128 = 1000;
pub const PULSE_DEPTH: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animation {
    Fade,
    Pulse,
    Both,
}

impl Animation {
    pub fn for_code(code: &str) -> Self {
        match code {
            "fade" => Self::Fade,
            "pulse" => Self::Pulse,
            "both" => Self::Both,
            _ => Self::Both,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Fade => "fade",
            Self::Pulse => "pulse",
            Self::Both => "both",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Fade => Self::Pulse,
            Self::Pulse => Self::Both,
            Self::Both => Self::Fade,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fade => "fade",
            Self::Pulse => "pulse",
            Self::Both => "fade + pulse",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eaten {
    pub food: i32,
    pub saturation: f32,
}

pub fn eaten(food: i32, saturation: f32, nutrition: u32, added: f32) -> Eaten {
    let food = (food + nutrition as i32).clamp(0, MAX_FOOD);
    Eaten {
        food,
        saturation: (saturation + added).clamp(0.0, food as f32),
    }
}

pub fn exhaustion_shown(visible: bool, exhaustion: f32) -> Option<f32> {
    (visible && exhaustion.is_finite()).then(|| exhaustion.clamp(0.0, MAX_EXHAUSTION))
}

pub fn strip_width(exhaustion: f32) -> usize {
    (exhaustion.clamp(0.0, MAX_EXHAUSTION) / MAX_EXHAUSTION * STRIP_WIDTH as f32) as usize
}

pub fn saturation_frame(share: f32) -> usize {
    if share >= 1.0 {
        3
    } else if share > 0.5 {
        2
    } else if share > 0.25 {
        1
    } else {
        0
    }
}

pub fn saturation_gain_start(saturation: f32) -> usize {
    (saturation.clamp(0.0, MAX_FOOD as f32) / 2.0).floor() as usize
}

pub fn saturation_icons(saturation: f32) -> impl Iterator<Item = (usize, usize)> {
    let s = saturation.clamp(0.0, MAX_FOOD as f32) / 2.0;
    (0..s.ceil() as usize).map(move |i| (i, saturation_frame(s - i as f32)))
}

pub fn food_icons(from: i32, to: i32) -> impl Iterator<Item = (usize, bool)> {
    (from / 2..(to + 1) / 2).map(move |i| (i as usize, i * 2 + 1 == to))
}

pub fn heart_icons(from: f32, to: f32) -> impl Iterator<Item = (usize, bool)> {
    let start = (from.ceil() / 2.0).floor() as i32;
    let end = (to.ceil() / 2.0).ceil() as i32;
    let whole = to.ceil() as i32;
    (start..end).map(move |i| (i as usize, i * 2 + 1 == whole))
}

pub fn approach(alpha: f32, target: f32, dt_ms: f32) -> f32 {
    let step = dt_ms / FADE_MS;
    if alpha < target {
        (alpha + step).min(target)
    } else {
        (alpha - step).max(target)
    }
}

pub fn brightness(animation: Animation, present: bool, alpha: f32, now_ms: u128) -> f32 {
    let phase = (now_ms % PULSE_MS) as f32 / PULSE_MS as f32 * std::f32::consts::TAU;
    let pulse = 0.5 - 0.5 * phase.cos();
    match animation {
        Animation::Fade => alpha,
        Animation::Pulse => {
            if present {
                1.0 - PULSE_DEPTH * pulse
            } else {
                0.0
            }
        }
        Animation::Both => {
            let ramp = ((alpha - 0.9) / 0.1).clamp(0.0, 1.0);
            alpha * (1.0 - PULSE_DEPTH * pulse * ramp)
        }
    }
}

pub fn fade(argb: u32, alpha: f32) -> u32 {
    let a = ((argb >> 24) as f32 * alpha) as u32;
    (a << 24) | (argb & 0x00FF_FFFF)
}

pub fn dim(argb: u32, factor: f32) -> u32 {
    let scale = |c: u32| ((c as f32) * factor) as u32;
    let r = scale((argb >> 16) & 0xFF);
    let g = scale((argb >> 8) & 0xFF);
    let b = scale(argb & 0xFF);
    (argb & 0xFF00_0000) | (r << 16) | (g << 8) | b
}

pub fn regeneration_heal(duration: i32, amplifier: i32) -> f32 {
    (duration / (50 >> (amplifier & 31)).max(1)) as f32
}

pub fn estimated_heal(
    mut food: i32,
    mut saturation: f32,
    mut exhaustion: f32,
    natural: bool,
) -> f32 {
    if !natural || !exhaustion.is_finite() || !saturation.is_finite() {
        return 0.0;
    }
    let mut health = 0.0;
    while food >= 18 {
        while exhaustion > MAX_EXHAUSTION {
            exhaustion -= MAX_EXHAUSTION;
            if saturation > 0.0 {
                saturation = (saturation - 1.0).max(0.0);
            } else {
                food -= 1;
            }
        }
        if food >= 20 && saturation > f32::MIN_POSITIVE {
            let limited = saturation.min(REGEN_EXHAUSTION);
            let until = MAX_EXHAUSTION.next_up() - exhaustion;
            let iterations = ((until / limited).ceil() as i32).max(1) as f32;
            health += limited / REGEN_EXHAUSTION * iterations;
            exhaustion += limited * iterations;
        } else if food >= 18 {
            health += 1.0;
            exhaustion += REGEN_EXHAUSTION;
        }
    }
    health
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub saturation: bool,
    pub exhaustion: bool,
    pub preview: bool,
    /// Craftorio: the food tooltip (hunger and saturation icons on a food item's tooltip).
    pub tooltip: bool,
    pub animation: Animation,
}

pub const KEYS: [&str; 5] = ["numbers", "bars", "preview", "tooltip", "animation"];
pub const ANIMATION_KEY: &str = KEYS[4];

impl Default for Options {
    fn default() -> Self {
        Self {
            saturation: true,
            exhaustion: true,
            preview: true,
            tooltip: true,
            animation: Animation::Both,
        }
    }
}

impl Options {
    pub fn from_settings(get: impl Fn(&str) -> Option<String>) -> Self {
        let on = |key: &str| !matches!(get(key).as_deref(), Some("off"));
        Self {
            saturation: on(KEYS[0]),
            exhaustion: on(KEYS[1]),
            preview: on(KEYS[2]),
            tooltip: on(KEYS[3]),
            animation: Animation::for_code(get(ANIMATION_KEY).as_deref().unwrap_or("")),
        }
    }

    pub fn get(&self, index: usize) -> bool {
        match index {
            0 => self.saturation,
            1 => self.exhaustion,
            2 => self.preview,
            _ => self.tooltip,
        }
    }
}

pub fn flag_text(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

pub fn labels(options: Options) -> Vec<String> {
    let names = [
        "Saturation icons",
        "Exhaustion strip",
        "Held food preview",
        "Food tooltip",
    ];
    let mut out: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(i, name)| format!("{name}: {}", flag_text(options.get(i))))
        .collect();
    out.push(format!("Animation: {}", options.animation.name()));
    out
}

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;
