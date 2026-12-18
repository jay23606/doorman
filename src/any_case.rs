//! Names compared in any case, as people write JOARIUM as joarium.

/// `text` with case set aside: two texts that differ only in case come out
/// the same, ß and SS, ς and σ included. Lowercasing alone keeps those
/// apart, as a capital can be two letters and a small letter depend on
/// its place.
///
/// Each character goes to small letters, capitals, then small letters
/// again; the first step is for ẞ, whose capital is itself but whose small
/// letter ß is SS in capitals. This agrees with Unicode's case folding but
/// for ı, which it takes for i, and letters newer than the standard
/// library. One character at a time, so a part of a text folds as it
/// does inside it.
pub fn folded(text: &str) -> String {
    let chars = text.chars().flat_map(char::to_lowercase);
    let chars = chars.flat_map(char::to_uppercase);
    chars.flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Names to try in any case: any text, or letters that have a case,
    /// which any text holds few of.
    pub fn names() -> impl Strategy<Value = String> {
        prop_oneof!["\\PC{1,12}", "[\\p{Lu}\\p{Ll}\\p{Lt}]{1,12}"]
    }

    fn same(one: &str, other: &str) -> bool {
        folded(one) == folded(other)
    }

    #[test]
    fn sets_case_aside_as_unicode_folds_it() {
        assert!(same("Straße", "STRASSE"), "a capital of two letters");
        assert!(same("ﬀ", "FF"), "a ligature");
        assert!(same("ΟΔΟΣ", "οδοσ"), "a final sigma");
        assert!(same("\u{212A}", "k"), "the Kelvin sign");
        assert!(same("µ", "μ"), "the micro sign");
    }

    #[test]
    fn takes_the_turkish_i_without_a_dot_for_an_i() {
        // Unicode keeps ı apart; its capital is I, so here it matches i.
        assert!(same("IŞIK", "ışık"));
        // İ folds to i with a dot above, as only Turkish reads it as i.
        assert!(!same("İ", "i"));
    }

    /// Every character with a case, all 3,000 or so, not a sample: one
    /// without a case folds to itself, so has nothing to check.
    #[test]
    fn folds_every_character_as_its_capitals_and_small_letters() {
        let has_case = |c: &char| !c.to_lowercase().eq([*c]) || !c.to_uppercase().eq([*c]);
        for c in (char::MIN..=char::MAX).filter(has_case) {
            let (text, once) = (c.to_string(), folded(&c.to_string()));
            assert_eq!(folded(&text.to_uppercase()), once, "{c} in capitals");
            assert_eq!(folded(&text.to_lowercase()), once, "{c} in small letters");
            assert_eq!(folded(&once), once, "{c} folded twice");
        }
    }
}
