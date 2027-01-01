//! bot.json: what a bot is called and where it can play. The site checks the same things when you load your file.

use crate::API;
use crate::game::Game;
use crate::rules::{State, Table};
use serde_json::Value;

/// bot.json, read and checked.
#[derive(Clone, PartialEq, Debug)]
pub struct Meta {
    pub name: String,
    pub about: String,
    /// Every table the bot plays at.
    pub tables: Vec<Table>,
}

/// Read bot.json. An error says what to change in it.
pub fn check_meta(json: &str) -> Result<Meta, String> {
    let json: Value = serde_json::from_str(json).map_err(|e| format!("this isn't valid JSON: {e}"))?;
    if !json.is_object() {
        return Err("it must be an object: { … }".into());
    }
    if json["api"].as_u64() != Some(API) {
        return Err(format!("\"api\" must be {API}"));
    }
    if json["game"] != State::ID {
        return Err(format!("\"game\" must be \"{}\"", State::ID));
    }
    let words = |key: &str| json[key].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let length = |text: &str| text.encode_utf16().count(); // as the site counts
    let name = words("name");
    if !(2..=16).contains(&length(&name)) {
        return Err(format!("\"name\" must have 2 to 16 characters, and \"{name}\" has {}", length(&name)));
    }
    if !name.starts_with(char::is_alphanumeric) || !name.chars().all(|c| c.is_alphanumeric() || " '’.-".contains(c)) {
        return Err("\"name\" can have letters, digits, spaces, apostrophes, dots and hyphens, and must start with a letter or digit".into());
    }
    let about = words("about");
    if length(&about) > 140 {
        return Err(format!("\"about\" can have at most 140 characters, and it has {}", length(&about)));
    }
    Ok(Meta { name, about, tables: State::tables(&json["supports"])? })
}

/// For a bot's build.rs: stop the build when its bot.json has a mistake.
pub fn check_at_build() {
    println!("cargo::rerun-if-changed=bot.json");
    let checked = std::fs::read_to_string("bot.json").map_err(|e| e.to_string()).and_then(|json| check_meta(&json));
    if let Err(problem) = checked {
        println!("cargo::error=bot.json: {problem}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> String {
        format!(
            r#"{{ "api": 1, "game": "{}", "name": " Slow  Pebble ", "about": "Slow and steady.", "supports": {} }}"#,
            State::ID,
            State::SUPPORTS
        )
    }

    #[test]
    fn reads_a_good_one() {
        let meta = check_meta(&good()).unwrap();
        assert_eq!(meta.name, "Slow Pebble");
        assert!(!meta.tables.is_empty());
    }

    #[test]
    fn names_the_mistake() {
        for (from, to, says) in [
            ("\"api\": 1", "\"api\": 2", "\"api\" must be 1"),
            (State::ID, "chess", "\"game\""),
            (" Slow  Pebble ", "P", "2 to 16"),
            (" Slow  Pebble ", "<b>Pebble", "letters"),
            ("Slow and steady.", &"x".repeat(141), "140"),
            ("\"players\":[", "\"players\":[9,", "\"players\""),
            (State::SUPPORTS, "{}", "\"players\""),
            (State::SUPPORTS, "{", "JSON"),
        ] {
            let error = check_meta(&good().replace(from, to)).unwrap_err();
            assert!(error.contains(says), "{error}");
        }
    }
}
