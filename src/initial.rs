//! The initial on a colored circle that stands for a profile without a
//! picture, as Chrome draws it.

/// Chrome's grey for profiles that never picked a color.
pub const NEUTRAL: u32 = 0xFF8E_8E93;

pub fn first_letter(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// Black on light circles, white on dark ones.
pub fn text_color_on(argb: u32) -> u32 {
    let [_, r, g, b] = argb.to_be_bytes().map(f64::from);
    let light = 0.299 * r + 0.587 * g + 0.114 * b > 160.0;
    if light { 0xFF00_0000 } else { 0xFFFF_FFFF }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_letter_in_capitals() {
        assert_eq!(first_letter("work"), "W");
        assert_eq!(first_letter("ébano"), "É");
        assert_eq!(first_letter(""), "");
    }

    const BLACK: u32 = 0xFF00_0000;
    const WHITE: u32 = 0xFFFF_FFFF;

    #[test]
    fn writes_dark_on_light_circles_and_light_on_dark_ones() {
        assert_eq!(text_color_on(0xFFFF_F176), BLACK);
        assert_eq!(text_color_on(0xFF1A_73E8), WHITE);
    }

    #[test]
    fn takes_a_circle_as_light_only_past_160_of_255() {
        assert_eq!(text_color_on(0xFFA0_A0A0), WHITE);
        assert_eq!(text_color_on(0xFFA1_A1A1), BLACK);
    }

    #[test]
    fn counts_green_as_the_brightest_and_blue_as_the_darkest() {
        // No color alone is light, not even green, which counts the most.
        for alone in [0xFFFF_0000, 0xFF00_FF00, 0xFF00_00FF] {
            assert_eq!(text_color_on(alone), WHITE, "{alone:X}");
        }
        assert_eq!(text_color_on(0xFFFF_FF00), BLACK, "yellow");
        assert_eq!(text_color_on(0xFF00_FFFF), BLACK, "cyan");
        assert_eq!(text_color_on(0xFFFF_00FF), WHITE, "magenta");
    }

    /// What holds for any color, whatever the threshold.
    mod properties {
        use super::*;
        use proptest::prelude::*;

        /// A color, and the same color with one channel raised.
        fn color_and_lighter() -> impl Strategy<Value = (u32, u32)> {
            (any::<u32>(), 0..3u32, 1..=255u32).prop_map(|(argb, channel, more)| {
                let shift = channel * 8;
                let raised = (((argb >> shift) & 0xFF) + more).min(0xFF);
                (argb, argb & !(0xFF << shift) | raised << shift)
            })
        }

        proptest! {
            #[test]
            fn writes_black_or_white_whatever_the_alpha(argb in any::<u32>()) {
                let text = text_color_on(argb);
                prop_assert!(text == BLACK || text == WHITE);
                prop_assert_eq!(text, text_color_on(argb | 0xFF00_0000));
            }

            /// Monotonic: lighter in, never lighter out.
            #[test]
            fn never_turns_white_on_a_lighter_circle((argb, lighter) in color_and_lighter()) {
                prop_assert!(text_color_on(argb) == WHITE || text_color_on(lighter) == BLACK);
            }
        }
    }
}
