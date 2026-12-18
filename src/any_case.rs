//! Names compared in any case, as people write JOARIUM as joarium.

/// `text` with case set aside: two texts that differ only in case come out
/// the same.
pub fn folded(text: &str) -> String {
    text.to_lowercase()
}
