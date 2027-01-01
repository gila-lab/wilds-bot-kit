//! What the interface and the tools need to know about a game's rules. `rules.rs` says it for this kit's game.

use crate::rules::Rng;
use serde_json::{Map, Value};
use std::fmt::{Debug, Display};

/// The settings a game is played with, as the site writes them in a question: `"players":3` and so on.
pub type Setup = Map<String, Value>;

/// Who has to do something now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Waiting {
    /// One player.
    For(usize),
    /// Each of these, at the same time: nobody sees what another does until all of them are done.
    Together(Vec<usize>),
    /// Nobody: something is drawn at random.
    Chance,
    /// Nobody: the game is over.
    Over,
}

/// The part of a game's settings that a bot can choose to support.
pub trait Table: Copy + PartialEq + Debug + Display {
    fn players(&self) -> usize;
    /// A short name without "-" in it, for the arena's games.
    fn code(&self) -> String;
    fn read(code: &str) -> Option<Self>;
}

pub trait Game: Clone + PartialEq + Debug {
    /// What bot.json and the site call the game.
    const ID: &str;
    /// Everything a bot can say it supports, as in bot.json.
    const SUPPORTS: &str;
    /// Whether players know things that others don't.
    const SECRETS: bool = false;
    /// Whether players win together. Then it depends on the sides how often a bot should win.
    const TEAMS: bool = false;

    type Table: Table;
    type Action;

    /// The tables that "supports" in bot.json comes down to.
    fn tables(supports: &Value) -> Result<Vec<Self::Table>, String>;
    /// The tables to play at when there is no bot.json.
    fn usual_tables() -> Vec<Self::Table> {
        let all = serde_json::from_str(Self::SUPPORTS).expect("SUPPORTS is JSON");
        Self::tables(&all).expect("SUPPORTS is supported")
    }
    fn number(action: Self::Action) -> u32;

    // ----- the game as one seat knows it -----

    /// A new game with these settings, as `seat` knows it.
    fn start(setup: &Setup, seat: usize) -> Result<Self, String>;
    fn waiting(&self) -> Waiting;
    /// The numbers of what the player to move may do.
    fn legal_numbers(&self) -> Vec<u32>;
    /// Do an action for the player to move.
    fn act(&mut self, action: u32) -> Result<(), String>;
    /// This came out of the bag.
    fn drawn(&mut self, _what: u32) -> Result<(), String> {
        Err("nothing is drawn in this game".into())
    }
    /// For [`Waiting::Together`]: go to the start of `seat`'s turn.
    fn go_to(&mut self, _seat: usize) {}
    /// For [`Waiting::Together`]: whether this action is the last of the turn.
    fn ends_turn(&self, _action: u32) -> bool {
        true
    }

    // ----- what players write to each other, in a game where they do -----

    /// The words that go with an action.
    fn words(_action: &Self::Action) -> Option<String> {
        None
    }
    /// The next action with words has these. An error says what the site has against them.
    fn hear(&mut self, _words: &str) -> Result<(), String> {
        Err("nobody says anything in this game".into())
    }

    // ----- the whole game, for the arena -----

    /// Settings for a new game at this table. They may hold secrets.
    fn deal(table: Self::Table, rng: &mut Rng) -> Setup;
    /// Draw something at random and say what.
    fn draw_any(&mut self, _rng: &mut Rng) -> u32 {
        unreachable!("nothing is drawn in this game")
    }
    /// The settings and the events so far as the site tells them to `seat`.
    fn told(&self, setup: &Setup, events: &[u32], _seat: usize) -> (Setup, Vec<u32>) {
        (setup.clone(), events.to_vec())
    }
    /// The seats from first to last place.
    fn places(&self) -> Vec<usize>;
    fn won(&self, seat: usize) -> bool {
        self.places()[0] == seat
    }
    /// Everything `seat` can see on the table, the way the site's own rules write it. For the tests.
    fn seen_by(&self, seat: usize) -> Value;

    // ----- words, for `cargo arena --repeat` -----

    /// The round or epoch, when that is worth a heading.
    fn chapter(&self) -> Option<String> {
        None
    }
    /// The position in a few lines. `name` is what the bot in a seat is called.
    fn describe(&self, name: &dyn Fn(usize) -> String) -> String;
    fn action_text(&self, action: u32) -> String;
    fn draw_text(&self, _what: u32, _name: &dyn Fn(usize) -> String) -> String {
        String::new()
    }
}

/// A list under "supports" with at least one of the values the site knows, and none twice.
pub fn some_of<T: PartialEq + Copy + Debug>(
    supports: &Value,
    key: &str,
    all: &[T],
    read: impl Fn(&Value) -> Option<T>,
) -> Result<Vec<T>, String> {
    let list: Option<Vec<T>> = supports[key].as_array().and_then(|list| list.iter().map(read).collect());
    let picked = |list: &[T]| all.iter().copied().filter(|x| list.contains(x)).collect::<Vec<T>>();
    match list {
        Some(list) if !list.is_empty() && picked(&list).len() == list.len() => Ok(picked(&list)),
        _ => Err(format!("\"supports\": \"{key}\" must list some of {all:?}, each at most once")),
    }
}

/// The table sizes under "supports".
pub fn players_of(supports: &Value, all: &[usize]) -> Result<Vec<usize>, String> {
    some_of(supports, "players", all, |v| v.as_u64().map(|n| n as usize))
}

/// Settings out of `json!({ … })`.
pub fn setup(json: Value) -> Setup {
    let Value::Object(setup) = json else { panic!("settings are an object") };
    setup
}

/// A number in a question.
pub fn number(json: &Setup, key: &str) -> Result<u64, String> {
    json.get(key).and_then(Value::as_u64).ok_or(format!("\"{key}\" isn't a number"))
}

/// A list of numbers in a question.
pub fn numbers<T: TryFrom<u64>>(json: &Setup, key: &str) -> Result<Vec<T>, String> {
    let list = json.get(key).and_then(Value::as_array).ok_or(format!("\"{key}\" isn't a list"))?;
    list.iter().map(|n| n.as_u64().and_then(|n| n.try_into().ok()).ok_or(format!("\"{key}\" has {n} in it"))).collect()
}

/// A yes or no in a question.
pub fn yes(json: &Setup, key: &str) -> Result<bool, String> {
    json.get(key).and_then(Value::as_bool).ok_or(format!("\"{key}\" isn't true or false"))
}
