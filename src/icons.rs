pub const SATURATION: [&[&str]; 4] = [
    &[
        ".........",
        ".........",
        ".........",
        ".........",
        "......a..",
        "......a..",
        ".....b.aa",
        "......b.a",
        "......bb.",
    ],
    &[
        "...c.....",
        "....d....",
        ".....a...",
        "......a..",
        "......a..",
        "......a..",
        "....bb.aa",
        "......b.a",
        "......bb.",
    ],
    &[
        "..cc.....",
        "....d....",
        ".....a...",
        "......a..",
        "......a..",
        "..b...a..",
        "...bbb.aa",
        "......b.a",
        "......bb.",
    ],
    &[
        "..cc.....",
        ".d..d....",
        "a....a...",
        "a.....a..",
        ".b....a..",
        "..b...a..",
        "...bbb.aa",
        "......b.a",
        "......bb.",
    ],
];

pub const HEART: &[&str] = &[
    "..ee.ee..",
    ".effeffe.",
    "efcggggfe",
    "eggggggge",
    "ehggggghe",
    ".ehggghe.",
    "..ehghe..",
    "...eie...",
    "....e....",
];

pub const FOOD: &[&str] = &[
    "..ee.....",
    ".efhe....",
    "efcfde...",
    "ehfdbde..",
    ".ejbbbe..",
    "..ejbbe..",
    "...eeecee",
    "......ece",
    "......ee.",
];

/// The number of colours of a palette: the letters `a` to `j` of the grids.
pub const COLORS: usize = 10;

pub const PALETTE: [u32; COLORS] = [
    0xFFC2A100, 0xFF9F8609, 0xFFE9D262, 0xFFDDC241, 0xFF0A0A0A, 0xFFE01700, 0xFFFB1900, 0xFFAB1200, 0xFF9B1100,
    0xFF282828,
];

/// Craftorio: the food icon of a food with a harmful effect (rotten flesh): the meat and the bone in greens, as the
/// game's own hunger-effect food icon. Our own colours; the outline and the other letters stay.
pub const ROTTEN: [u32; COLORS] = {
    let mut p = PALETTE;
    p[1] = 0xFF6E7A2E; // b: the bone's shade
    p[2] = 0xFFB9C46A; // c: the bone's light
    p[3] = 0xFF94A148; // d: the bone
    p[5] = 0xFF5E8C1E; // f: the meat
    p[7] = 0xFF3F6116; // h: the meat's shade
    p
};

/// The palette of a food icon.
pub fn food_palette(rotten: bool) -> &'static [u32; COLORS] {
    if rotten { &ROTTEN } else { &PALETTE }
}

pub fn color_in(palette: &[u32; COLORS], ch: u8) -> u32 {
    palette[usize::from(ch - b'a')]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn green(argb: u32) -> bool {
        let (r, g, b) = ((argb >> 16) & 0xFF, (argb >> 8) & 0xFF, argb & 0xFF);
        g > r && g > b
    }

    #[test]
    fn the_rotten_food_icon_is_green_with_the_same_outline() {
        for row in FOOD {
            for ch in row.bytes().filter(|&c| c != b'.') {
                let (plain, rotten) = (color_in(&PALETTE, ch), color_in(&ROTTEN, ch));
                match ch {
                    b'b' | b'c' | b'd' | b'f' | b'h' => assert!(green(rotten) && !green(plain), "{}", ch as char),
                    _ => assert_eq!(plain, rotten),
                }
            }
        }
        assert_eq!(food_palette(false), &PALETTE);
        assert_eq!(food_palette(true), &ROTTEN);
    }
}
