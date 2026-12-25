//! What each key does in the picker, besides typing and Return.

use gtk::gdk::{Key, ModifierType};

/// The digits that open a row with Ctrl, from the first row down: in the
/// order of the keyboard, where 0 comes after 9.
const DIGITS: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];

#[derive(Debug, PartialEq)]
pub enum Command {
    Up,
    Down,
    Cancel,
    /// Open the row at this position, counting from 0.
    Open(usize),
}

pub fn command(key: Key, modifiers: ModifierType) -> Option<Command> {
    match key {
        Key::Up => Some(Command::Up),
        Key::Down => Some(Command::Down),
        Key::Escape => Some(Command::Cancel),
        _ => shortcut(key, modifiers).map(Command::Open),
    }
}

/// The digit that opens the row at `position` with Ctrl, if one does.
pub fn digit(position: usize) -> Option<u32> {
    DIGITS.get(position).copied()
}

/// The position Ctrl and a digit stand for, with no other modifier held.
fn shortcut(key: Key, modifiers: ModifierType) -> Option<usize> {
    let others = ModifierType::SHIFT_MASK | ModifierType::ALT_MASK | ModifierType::SUPER_MASK;
    let control_only =
        modifiers.contains(ModifierType::CONTROL_MASK) && !modifiers.intersects(others);
    let typed = key.to_unicode()?.to_digit(10)?;
    let position = DIGITS.iter().position(|&digit| digit == typed);
    position.filter(|_| control_only)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_with_the_arrows_and_cancels_with_escape() {
        let plain = ModifierType::empty();
        assert_eq!(command(Key::Up, plain), Some(Command::Up));
        assert_eq!(command(Key::Down, plain), Some(Command::Down));
        assert_eq!(command(Key::Escape, plain), Some(Command::Cancel));
    }

    #[test]
    fn opens_rows_with_control_and_a_digit() {
        let control = ModifierType::CONTROL_MASK;
        assert_eq!(command(Key::_3, control), Some(Command::Open(2)));
        assert_eq!(command(Key::_9, control), Some(Command::Open(8)));
        assert_eq!(command(Key::_0, control), Some(Command::Open(9)));
        assert_eq!(command(Key::KP_0, control), Some(Command::Open(9)));
        assert_eq!(command(Key::c, control), None);
        assert_eq!(command(Key::_3, ModifierType::empty()), None);
        assert_eq!(command(Key::_3, control | ModifierType::SHIFT_MASK), None);
    }

    #[test]
    fn the_first_ten_rows_have_a_digit_the_tenth_0() {
        let digits: Vec<_> = (0..12).map_while(digit).collect();
        assert_eq!(digits, [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);
    }

    #[test]
    fn opens_no_row_when_alt_or_super_is_held_with_control() {
        // Ctrl+Alt+digit and Super+digit belong to the desktop on many.
        let control = ModifierType::CONTROL_MASK;
        for other in [ModifierType::ALT_MASK, ModifierType::SUPER_MASK] {
            assert_eq!(command(Key::_3, control | other), None, "{other:?}");
        }
    }
}
