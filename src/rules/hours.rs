//! The hours of the day a rule holds in, written "HH:MM-HH:MM".

/// Minutes since midnight, `start` included and `end` not.
#[derive(Debug, PartialEq)]
pub(super) struct Hours {
    start: u16,
    end: u16,
}

impl Hours {
    /// The hours `text` gives, or what is wrong with it.
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let ends = text.split_once('-');
        let ends = ends.and_then(|(start, end)| Some((minute(start)?, minute(end)?)));
        // The same time twice could mean no time at all or the whole day.
        let range = ends.filter(|(start, end)| start != end);
        let hours = range.map(|(start, end)| Self { start, end });
        hours.ok_or_else(|| format!("bad hours \"{text}\""))
    }

    /// A start later than the end wraps past midnight.
    pub(super) fn contains(&self, minute: u16) -> bool {
        let (after_start, before_end) = (minute >= self.start, minute < self.end);
        if self.start > self.end {
            after_start || before_end
        } else {
            after_start && before_end
        }
    }
}

/// Minutes since midnight for "HH:MM".
fn minute(text: &str) -> Option<u16> {
    let (hour, minute) = text.split_once(':')?;
    Some(two_digits(hour, 24)? * 60 + two_digits(minute, 60)?)
}

fn two_digits(text: &str, below: u16) -> Option<u16> {
    let digits = text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit());
    let number = text.parse().ok().filter(|&n| n < below);
    number.filter(|_| digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_ends_as_minutes_since_midnight() {
        let (start, end) = (540, 1110);
        assert_eq!(Hours::parse("09:00-18:30"), Ok(Hours { start, end }));
    }

    #[test]
    fn rejects_hours_it_cannot_read() {
        let bad = [
            "09:00",
            "9:00-18:00",
            "09:00-24:00",
            "09:60-18:00",
            "09-18",
            "+9:00-18:00",
            "09:00-09:00",
        ];
        for text in bad {
            assert!(Hours::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn includes_the_first_minute_of_the_hours_and_not_the_last() {
        let hours = Hours {
            start: 540,
            end: 1080,
        };
        let held = [539, 540, 1079, 1080].map(|minute| hours.contains(minute));
        assert_eq!(held, [false, true, true, false]);
    }

    #[test]
    fn wraps_past_midnight_when_the_hours_start_later_than_they_end() {
        let night = Hours {
            start: 1320,
            end: 120,
        };
        let held = [1319, 1320, 0, 119, 120].map(|minute| night.contains(minute));
        assert_eq!(held, [false, true, true, true, false]);
    }
}
