//! Reads the rules file's JSON. Anything it does not understand rejects the
//! whole file: a rule half read could open links where nobody asked.

use super::{Rule, hours::Hours, row::RowName};
use serde_json::{Map, Value};

const KEYS: [&str; 6] = ["url", "app", "days", "hours", "browser", "profile"];
/// In the order of `Moment::weekday`.
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// The rules in `json`, or what is wrong with it.
pub(super) fn rules(json: &str) -> Result<Vec<Rule>, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = value.as_array().ok_or("not a list of rules")?;
    list.iter().map(rule).collect()
}

fn rule(value: &Value) -> Result<Rule, String> {
    let object = value.as_object().ok_or("a rule is not an object")?;
    if let Some(key) = object.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("unknown key \"{key}\""));
    }
    Ok(Rule {
        url: url(object)?,
        app: text(object, "app")?,
        days: object.get("days").map(days).transpose()?,
        hours: text(object, "hours")?
            .map(|h| Hours::parse(&h))
            .transpose()?,
        row: row(object)?,
    })
}

fn row(object: &Map<String, Value>) -> Result<RowName, String> {
    let browser = text(object, "browser")?.ok_or("a rule has no browser")?;
    let profile = text(object, "profile")?;
    Ok(RowName { browser, profile })
}

fn text(object: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    let string = |value: &Value| {
        let text = value.as_str().map(String::from);
        text.ok_or_else(|| format!("\"{key}\" is not a string"))
    };
    object.get(key).map(string).transpose()
}

/// The text a link has to contain. Empty text is in every link, so it is
/// refused rather than left to open them all.
fn url(object: &Map<String, Value>) -> Result<Option<String>, String> {
    match text(object, "url")? {
        Some(url) if url.is_empty() => Err("\"url\" is empty".into()),
        url => Ok(url),
    }
}

fn days(value: &Value) -> Result<Vec<u8>, String> {
    let list = value.as_array().ok_or("\"days\" is not a list")?;
    list.iter().map(day).collect()
}

fn day(value: &Value) -> Result<u8, String> {
    let found = DAYS.iter().position(|&day| value.as_str() == Some(day));
    let number = found.map(|number| number as u8);
    number.ok_or_else(|| format!("unknown day {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_key_of_a_rule() {
        let json = r#"[{"url":"github.com","app":"Slack","days":["Sun","Sat"],
            "hours":"09:00-18:30","browser":"Brave","profile":"Work"}]"#;
        let rule = Rule {
            url: Some("github.com".into()),
            app: Some("Slack".into()),
            days: Some(vec![0, 6]),
            hours: Some(Hours::parse("09:00-18:30").unwrap()),
            row: RowName {
                browser: "Brave".into(),
                profile: Some("Work".into()),
            },
        };
        assert_eq!(rules(json), Ok(vec![rule]));
        assert_eq!(rules("[]"), Ok(vec![]));
    }

    #[test]
    fn says_what_is_wrong_with_the_file() {
        let bad = [
            ("{}", "not a list of rules"),
            ("[1]", "a rule is not an object"),
            (r#"[{"browser":"B","host":"x"}]"#, "unknown key \"host\""),
            (r#"[{"app":"Slack"}]"#, "a rule has no browser"),
            (r#"[{"browser":"B","url":""}]"#, "\"url\" is empty"),
            (r#"[{"browser":1}]"#, "\"browser\" is not a string"),
            (
                r#"[{"browser":"B","profile":null}]"#,
                "\"profile\" is not a string",
            ),
            (
                r#"[{"browser":"B","days":"Mon"}]"#,
                "\"days\" is not a list",
            ),
            (r#"[{"browser":"B","days":["mon"]}]"#, "unknown day \"mon\""),
            (
                r#"[{"browser":"B","hours":9}]"#,
                "\"hours\" is not a string",
            ),
            (r#"[{"browser":"B","hours":"9-18"}]"#, "bad hours \"9-18\""),
        ];
        for (json, reason) in bad {
            assert_eq!(rules(json), Err(reason.into()), "{json}");
        }
        assert!(rules("[").is_err());
    }

    #[test]
    fn rejects_the_whole_file_for_one_bad_rule() {
        let json = r#"[{"browser":"B"},{"browser":"B","hour":"09:00-10:00"}]"#;
        assert!(rules(json).is_err());
    }
}
