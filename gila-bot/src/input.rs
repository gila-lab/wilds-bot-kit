//! The question the site asks a bot, one line of JSON:
//!
//! ```json
//! {"api":1,"players":2,"expandedBag":false,"cards":[0,2,1,0,0],"starters":[3,1],"firstTiles":[40,7,61,22],"firstAnimals":[0,4,2,2],"seat":0,"seed":"9f86d081884c7d65","events":[],"legal":[2,82,162,242]}
//! ```
//!
//! First the game's settings, then the same for every game:
//!
//! * `events` is every action and everything that came out of the bag so far.
//! * `legal` is what the bot may do. It answers with one of these numbers.
//! * `turn` is only there when several players decide at the same time. It is what the bot has done in this turn so far,
//!   which isn't in `events` yet.

use crate::API;
use crate::game::{Game, Setup, Waiting, number, numbers};
use crate::rules::State;
use serde_json::{Value, json};

/// The game so far, as the site sends it.
#[derive(Clone, PartialEq, Debug)]
pub struct Input {
    pub setup: Setup,
    /// The bot's own seat.
    pub seat: usize,
    /// New for every question. Use it for all randomness.
    pub seed: u64,
    pub events: Vec<u32>,
    pub turn: Option<Vec<u32>>,
    pub legal: Vec<u32>,
}

impl Input {
    pub fn parse(json: &[u8]) -> Result<Input, String> {
        let json: Value = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        let Value::Object(mut json) = json else { return Err("the question isn't an object".into()) };
        if number(&json, "api")? != API {
            return Err(format!("the site speaks version {} and this bot version {API}", json["api"]));
        }
        let seed = json.get("seed").and_then(Value::as_str).ok_or("\"seed\" isn't text")?;
        let mut input = Input {
            seat: number(&json, "seat")? as usize,
            seed: u64::from_str_radix(seed, 16).map_err(|e| format!("\"seed\": {e}"))?,
            events: numbers(&json, "events")?,
            turn: json.contains_key("turn").then(|| numbers(&json, "turn")).transpose()?,
            legal: numbers(&json, "legal")?,
            setup: Setup::new(),
        };
        json.retain(|key, _| !["api", "seat", "seed", "events", "turn", "legal"].contains(&key.as_str()));
        input.setup = json;
        Ok(input)
    }

    pub fn to_json(&self) -> String {
        let Input { setup, seat, seed, events, turn, legal } = self;
        let setup: String = setup.iter().map(|(key, value)| format!("\"{key}\":{value},")).collect();
        let (events, legal) = (json!(events), json!(legal));
        let turn = turn.as_ref().map_or(String::new(), |turn| format!(r#","turn":{}"#, json!(turn)));
        format!(r#"{{"api":{API},{setup}"seat":{seat},"seed":"{seed:016x}","events":{events}{turn},"legal":{legal}}}"#)
    }

    /// The game after all the events, as the bot knows it.
    pub fn state(&self) -> Result<State, String> {
        let mut game = State::start(&self.setup, self.seat)?;
        for (i, &event) in self.events.iter().enumerate() {
            let done = if game.waiting() == Waiting::Chance { game.drawn(event) } else { game.act(event) };
            done.map_err(|e| format!("event {i}: {e}"))?;
        }
        if let Some(turn) = &self.turn {
            game.go_to(self.seat);
            for &action in turn {
                game.act(action)?;
            }
        }
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_example() {
        let json = r#"{"api":1,"players":2,"expandedBag":false,"cards":[0,2,1,0,0],"starters":[3,1],"firstTiles":[40,7,61,22],"firstAnimals":[0,4,2,2],"seat":0,"seed":"9f86d081884c7d65","events":[],"legal":[2,82,162,242]}"#;
        let input = Input::parse(json.as_bytes()).unwrap();
        assert_eq!(input.state().unwrap().legal_numbers(), input.legal);
        assert_eq!(Input::parse(input.to_json().as_bytes()).unwrap(), input);
    }

    #[test]
    fn says_what_is_wrong() {
        assert!(Input::parse(b"{}").unwrap_err().contains("api"));
        assert!(Input::parse(br#"{"api":2}"#).unwrap_err().contains("version 2"));
    }
}
