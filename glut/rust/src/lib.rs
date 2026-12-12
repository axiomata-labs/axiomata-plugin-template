//! A plugin for Glut in Rust: it offers the model one tool, `days`, and shows a page. It asks for the right "tool"
//! alone (plugin.base.json): no command, no file, no storage — everything it needs comes in the call's arguments.
//! Built into a WebAssembly component by `scripts/release.sh` (target `wasm32-wasip2`). Every call meets a fresh
//! instance.

wit_bindgen::generate!({ path: "../wit", world: "glut", generate_all });

use axiomata::plugin::settings;
use axiomata::plugin::ui::{Block, Event, Node, Page};
use exports::axiomata::plugin::page;
use exports::glut::plugin::hooks::{self, Tool};

const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Days since 1970-01-01 of a `YYYY-MM-DD` date (Howard Hinnant's `days_from_civil`), checked to be a real day.
fn days(date: &str) -> Result<i64, String> {
    let bad = || format!("{date} is no date of the form YYYY-MM-DD");
    let mut parts = date
        .splitn(3, '-')
        .map(|part| part.parse::<i64>().map_err(|_| bad()));
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(bad());
    };
    let (year, month, day) = (year?, month?, day?);
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let length = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || day < 1
        || day > length[month as usize - 1]
    {
        return Err(bad());
    }
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    Ok(era * 146_097 + of_era_days - 719_468)
}

fn weekday(days: i64) -> &'static str {
    // 1970-01-01 was a Thursday.
    WEEKDAYS[(days + 3).rem_euclid(7) as usize]
}

struct Plugin;

impl hooks::Guest for Plugin {
    fn tools() -> Vec<Tool> {
        vec![Tool {
            name: "days".into(),
            description: "Counts the days from one date to another (YYYY-MM-DD) and names their weekdays.".into(),
            parameters: concat!(
                r#"{"type":"object","properties":{"from":{"type":"string"},"to":{"type":"string"}},"#,
                r#""required":["from","to"]}"#
            )
            .into(),
        }]
    }

    fn call_tool(name: String, arguments: String) -> Result<String, String> {
        if name != "days" {
            return Err(format!("no tool {name}"));
        }
        let arguments: serde_json::Value = serde_json::from_str(&arguments)
            .map_err(|_| "the arguments are a JSON object".to_owned())?;
        let date = |key: &str| {
            arguments
                .get(key)
                .and_then(|v| v.as_str())
                .ok_or(format!("{key} is missing"))
        };
        let (from, to) = (date("from")?, date("to")?);
        let (start, end) = (days(from)?, days(to)?);
        Ok(format!(
            "{} days from {from} ({}) to {to} ({}).",
            end - start,
            weekday(start),
            weekday(end)
        ))
    }
}

impl page::Guest for Plugin {
    fn show() -> Page {
        let (title, text) = if settings::language().starts_with("de") {
            (
                "Tage",
                "Das Modell zählt mit dem Werkzeug „days“ die Tage zwischen zwei Daten. Hier gibt es nichts \
                 einzustellen.",
            )
        } else {
            (
                "Days",
                "The model counts the days between two dates with the tool “days”. There is nothing to set here.",
            )
        };
        Page {
            nodes: vec![
                Node {
                    parent: None,
                    block: Block::Card(title.into()),
                },
                Node {
                    parent: Some(0),
                    block: Block::Text(text.into()),
                },
            ],
        }
    }

    fn handle(_: Event) -> Page {
        Self::show()
    }
}

export!(Plugin);
