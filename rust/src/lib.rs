//! A plugin for Hauch in Rust: it answers the hook `filter-recognised` and shows a page. Built into a WebAssembly
//! component by `scripts/release.sh` (target `wasm32-wasip2`). Every call meets a fresh instance: what must last goes
//! into `storage` (the right "storage" in plugin.base.json).

wit_bindgen::generate!({ path: "../wit", world: "plugin", generate_all });

use axiomata::plugin::ui::{Action, Block, Button, Event, Field, Node, Page};
use axiomata::plugin::{log, settings, storage};
use exports::axiomata::plugin::page;
use exports::hauch::plugin::hooks;

const KEY: &str = "greeting";
const HEARD: &str = "hallo welt";

fn kept() -> String {
    storage::get(KEY)
        .ok()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

fn show() -> Page {
    let (title, word, keep) = if settings::language().starts_with("de") {
        ("Beispiel", "Ersetzt „Hallo Welt“ durch", "Behalten")
    } else {
        ("Example", "Replaces “hello world” with", "Keep")
    };
    let field = Field {
        id: "instead".into(),
        label: word.into(),
        value: kept(),
        placeholder: "Hallo Hauch".into(),
    };
    Page {
        nodes: vec![
            Node {
                parent: None,
                block: Block::Card(title.into()),
            },
            Node {
                parent: Some(0),
                block: Block::Field(field),
            },
            Node {
                parent: Some(0),
                block: Block::Button(Button {
                    id: "keep".into(),
                    label: keep.into(),
                    primary: true,
                }),
            },
        ],
    }
}

struct Plugin;

impl page::Guest for Plugin {
    fn show() -> Page {
        show()
    }

    fn handle(event: Event) -> Page {
        if matches!(&event.action, Action::Clicked(id) if id == "keep") {
            let instead = event
                .fields
                .iter()
                .find(|(id, _)| id == "instead")
                .map(|(_, value)| value.as_str());
            if let Err(why) = storage::set(KEY, instead.unwrap_or_default().as_bytes()) {
                log::log(log::Level::Error, &format!("not kept: {why}"));
            }
        }
        show()
    }
}

impl hooks::Guest for Plugin {
    /// The text Hauch recognised; `None` leaves it as it is.
    fn filter_recognised(text: String, _language: Option<String>) -> Option<String> {
        let instead = kept();
        let at = text.to_lowercase().find(HEARD)?;
        // Lowercasing kept the byte positions here only because "hallo welt" is ASCII: a real plugin compares
        // character by character (see hauch-wortfilter).
        (!instead.is_empty()
            && text.is_char_boundary(at)
            && text.is_char_boundary(at + HEARD.len()))
        .then(|| format!("{}{instead}{}", &text[..at], &text[at + HEARD.len()..]))
    }
}

export!(Plugin);
