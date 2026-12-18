//! The initial on a colored circle that stands for a profile without a
//! picture, as Chrome draws it.

use unicode_segmentation::UnicodeSegmentation;

/// Chrome's grey for profiles that never picked a color.
pub const NEUTRAL: u32 = 0xFF8E_8E93;

/// The first character of `name` as a reader sees it, which can be several
/// code points: a flag, a letter and its accent, emoji joined into one. In
/// capitals, unless its capital takes two, as ß's does: the circle has
/// room for one.
pub fn first_letter(name: &str) -> String {
    let first = name.graphemes(true).next().unwrap_or_default();
    let capital = first.to_uppercase();
    if capital.graphemes(true).count() == 1 {
        capital
    } else {
        first.into()
    }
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

    #[test]
    fn takes_the_first_character_whole_as_a_reader_sees_it() {
        assert_eq!(first_letter("🇦🇷 Casa"), "🇦🇷", "a flag is two characters");
        assert_eq!(
            first_letter("e\u{301}bano"),
            "E\u{301}",
            "an accent can follow"
        );
        assert_eq!(first_letter("👨‍💻 Dev"), "👨‍💻", "emoji can be joined");
        assert_eq!(first_letter("ßeta"), "ß", "its capital is two letters");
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

    /// What holds for any name, and any color whatever the threshold.
    mod properties {
        use super::*;
        use crate::any_case::folded;
        use proptest::prelude::*;
        use unicode_segmentation::UnicodeSegmentation;

        /// Any text, or names built from what one character as a reader
        /// sees it can be made of: halves of flags, emoji and the joiner
        /// between them, skin tones, accents, letters whose capital is
        /// two letters or two of them in one.
        fn names() -> impl Strategy<Value = String> {
            let pieces = "[\\p{Regional_Indicator}\\p{Extended_Pictographic}\\p{Emoji_Modifier}\
                          \\p{Mn}\u{200D}eßǅ]{1,6}";
            prop_oneof!["\\PC{1,8}", pieces]
        }

        /// A color, and the same color with one channel raised.
        fn color_and_lighter() -> impl Strategy<Value = (u32, u32)> {
            (any::<u32>(), 0..3u32, 1..=255u32).prop_map(|(argb, channel, more)| {
                let shift = channel * 8;
                let raised = (((argb >> shift) & 0xFF) + more).min(0xFF);
                (argb, argb & !(0xFF << shift) | raised << shift)
            })
        }

        proptest! {
            /// unicode-segmentation is the oracle for where the first
            /// character ends; this checks the rest: one of them, the
            /// same letter in any case.
            #[test]
            fn takes_the_whole_first_character_in_any_case(name in names()) {
                let (initial, first) = (first_letter(&name), name.graphemes(true).next());
                prop_assert_eq!(initial.graphemes(true).count(), 1, "{:?}", initial);
                prop_assert_eq!(folded(&initial), folded(first.unwrap_or_default()));
            }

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
