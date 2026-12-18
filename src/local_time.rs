//! The day of the week and time of day where this computer is.

#[cfg(unix)]
#[path = "local_time/unix.rs"]
mod system;

/// A point in the week.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Days since Sunday.
    pub weekday: u8,
    /// Minutes since midnight.
    pub minute: u16,
}

/// Now in local time, or None when the system cannot tell.
pub fn now() -> Option<Moment> {
    let local = system::local_now()?;
    Some(Moment {
        weekday: local.tm_wday as u8,
        minute: (local.tm_hour * 60 + local.tm_min) as u16,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn date() -> Moment {
        let output = Command::new("/bin/date").arg("+%w %H %M").output();
        let text = String::from_utf8(output.unwrap().stdout).unwrap();
        let parts: Vec<u16> = text
            .split_whitespace()
            .map(|p| p.parse().unwrap())
            .collect();
        Moment {
            weekday: parts[0] as u8,
            minute: parts[1] * 60 + parts[2],
        }
    }

    #[test]
    fn agrees_with_the_date_command() {
        let before = date();
        let now = now().unwrap();
        let after = date();
        assert!(
            now == before || now == after,
            "{now:?} {before:?} {after:?}"
        );
    }
}
