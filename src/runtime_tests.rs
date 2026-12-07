use super::*;

#[test]
fn eating_caps_food_and_saturation_as_the_game_does() {
    let e = eaten(18, 1.0, 6, 3.6);
    assert_eq!(e.food, 20);
    assert!((e.saturation - 4.6).abs() < 1e-5);
    let e = eaten(0, 0.0, 0, 0.0);
    assert_eq!((e.food, e.saturation), (0, 0.0));
}

#[test]
fn saturation_never_exceeds_the_food_left() {
    let e = eaten(4, 3.0, 2, 10.0);
    assert_eq!(e.food, 6);
    assert_eq!(e.saturation, 6.0);
}

#[test]
fn exhaustion_is_shown_only_where_the_game_counts_it() {
    assert_eq!(exhaustion_shown(true, 2.5), Some(2.5));
    assert_eq!(exhaustion_shown(false, 2.5), None);
    assert_eq!(exhaustion_shown(true, f32::NAN), None);
    assert_eq!(exhaustion_shown(true, 7.0), Some(MAX_EXHAUSTION));
}

#[test]
fn strip_shows_the_exhaustion_share_of_81_pixels() {
    assert_eq!(strip_width(0.0), 0);
    assert_eq!(strip_width(2.0), 40);
    assert_eq!(strip_width(4.0), 81);
}

#[test]
fn saturation_frames_change_at_the_original_thresholds() {
    assert_eq!(saturation_frame(1.0), 3);
    assert_eq!(saturation_frame(0.75), 2);
    assert_eq!(saturation_frame(0.5), 1);
    assert_eq!(saturation_frame(0.25), 0);
}

#[test]
fn saturation_icons_cover_the_saturation_in_pairs() {
    assert_eq!(saturation_icons(0.0).count(), 0);
    let frames: Vec<usize> = saturation_icons(5.0).map(|(_, f)| f).collect();
    assert_eq!(frames, vec![3, 3, 1]);
}

#[test]
fn saturation_gain_redraws_the_partly_filled_icon() {
    assert_eq!(saturation_gain_start(4.6), 2);
    assert_eq!(saturation_gain_start(4.0), 2);
    assert_eq!(saturation_gain_start(0.0), 0);
}

#[test]
fn food_icons_cover_the_food_points_restored() {
    let v: Vec<_> = food_icons(10, 16).collect();
    assert_eq!(v, vec![(5, false), (6, false), (7, false)]);
    let v: Vec<_> = food_icons(10, 15).collect();
    assert_eq!(v, vec![(5, false), (6, false), (7, true)]);
    assert_eq!(food_icons(20, 20).count(), 0);
}

#[test]
fn heart_icons_mark_the_half_heart_at_the_end() {
    let v: Vec<_> = heart_icons(10.0, 13.0).collect();
    assert_eq!(v, vec![(5, false), (6, true)]);
    assert_eq!(heart_icons(20.0, 20.0).count(), 0);
}

#[test]
fn dim_darkens_colour_and_keeps_alpha() {
    assert_eq!(dim(0xFFFF_FFFF, 0.5), 0xFF7F_7F7F);
    assert_eq!(dim(0x80FF_0000, 1.0), 0x80FF_0000);
}

#[test]
fn fade_moves_toward_the_target_and_stops_there() {
    assert!((approach(0.0, 1.0, FADE_MS / 2.0) - 0.5).abs() < 1e-6);
    assert_eq!(approach(0.9, 1.0, 10_000.0), 1.0);
    assert_eq!(approach(0.5, 0.0, 10_000.0), 0.0);
}

#[test]
fn fade_scales_only_the_alpha_byte() {
    assert_eq!(fade(0xFF10_2030, 0.5), 0x7F10_2030);
    assert_eq!(fade(0xFF10_2030, 0.0) >> 24, 0);
}

#[test]
fn fade_animation_is_the_plain_alpha() {
    assert_eq!(brightness(Animation::Fade, true, 0.4, 0), 0.4);
    assert_eq!(brightness(Animation::Fade, false, 0.4, 500), 0.4);
}

#[test]
fn pulse_breathes_between_full_and_dimmed_while_present() {
    assert!((brightness(Animation::Pulse, true, 0.0, 0) - 1.0).abs() < 1e-5);
    assert!((brightness(Animation::Pulse, true, 0.0, 500) - 0.6).abs() < 1e-5);
    assert_eq!(brightness(Animation::Pulse, false, 1.0, 0), 0.0);
}

#[test]
fn both_fades_in_first_then_pulses() {
    assert_eq!(brightness(Animation::Both, true, 0.5, 500), 0.5);
    assert!((brightness(Animation::Both, true, 1.0, 500) - 0.6).abs() < 1e-5);
}

#[test]
fn animation_cycles_and_round_trips_its_key() {
    for a in [Animation::Fade, Animation::Pulse, Animation::Both] {
        assert_eq!(Animation::for_code(a.code()), a);
    }
    let mut a = Animation::Both;
    let mut seen = Vec::new();
    for _ in 0..3 {
        a = Animation::for_code(a.next().code());
        seen.push(a);
    }
    assert_eq!(
        seen,
        vec![Animation::Fade, Animation::Pulse, Animation::Both]
    );
    assert_eq!(Animation::for_code("nonsense"), Animation::Both);
    assert_eq!(Animation::Fade.next().next().next(), Animation::Fade);
}

#[test]
fn regeneration_heal_follows_the_game_tick_count() {
    assert_eq!(regeneration_heal(900, 0), 18.0);
    assert_eq!(regeneration_heal(900, 1), 36.0);
    assert_eq!(regeneration_heal(100, 6), 100.0);
}

#[test]
fn slow_regen_heals_one_health_per_iteration_at_eighteen_food() {
    assert_eq!(estimated_heal(18, 0.0, 0.0, true), 1.0);
    assert_eq!(estimated_heal(17, 0.0, 0.0, true), 0.0);
}

#[test]
fn no_natural_regeneration_means_no_estimate() {
    assert_eq!(estimated_heal(20, 10.0, 0.0, false), 0.0);
}

#[test]
fn estimate_is_zero_for_nonfinite_input_and_stays_finite() {
    assert_eq!(estimated_heal(20, 5.0, f32::NAN, true), 0.0);
    assert!(estimated_heal(20, 10.0, 3.9, true).is_finite());
}

#[test]
fn settings_default_to_on_and_read_off() {
    let all = Options::from_settings(|_| None);
    assert_eq!(all, Options::default());
    let some = Options::from_settings(|key| (key == "bars").then(|| "off".to_owned()));
    assert!(!some.exhaustion);
    assert!(some.saturation && some.preview);
}

#[test]
fn animation_setting_is_read_from_its_key() {
    let both = Options::from_settings(|key| (key == ANIMATION_KEY).then(|| "both".to_owned()));
    assert_eq!(both.animation, Animation::Both);
}

#[test]
fn labels_follow_keys() {
    let all = labels(Options::default());
    assert_eq!(all.len(), KEYS.len());
    assert_eq!(all[0], "Saturation icons: on");
    assert_eq!(all[3], "Food tooltip: on");
    assert_eq!(all[4], "Animation: fade + pulse");
    let off = Options {
        exhaustion: false,
        ..Options::default()
    };
    assert_eq!(labels(off)[1], "Exhaustion strip: off");
}

#[test]
fn fade_and_pulse_is_the_default_animation() {
    assert_eq!(Options::default().animation, Animation::Both);
    assert_eq!(Options::from_settings(|_| None).animation, Animation::Both);
}
