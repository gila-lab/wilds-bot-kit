//! Playing games between bots. `main.rs` is the `cargo arena` command; `tools/check-bot` uses this too.

mod bots;
mod game;
mod stats;

use gila_bot::game::Game;
use gila_bot::rules::{State, Table};
use gila_bot::{Choose, check_meta};

pub use bots::{BOTS, OPPONENTS};
pub use game::{GameId, Played, Trouble, play};
pub use stats::Stats;

pub struct Bot {
    /// What you call it on the command line.
    pub id: &'static str,
    pub choose: Choose,
    /// Its bot.json, or nothing for a bot that plays at every table.
    pub json: Option<&'static str>,
}

impl Bot {
    /// Every table it plays at.
    pub fn tables(&self) -> Result<Vec<Table>, String> {
        match self.json {
            Some(json) => Ok(check_meta(json)?.tables),
            None => Ok(State::usual_tables()),
        }
    }
}

pub fn find(id: &str) -> Result<&'static Bot, String> {
    let ids: Vec<&str> = BOTS.iter().map(|bot| bot.id).collect();
    BOTS.iter()
        .find(|bot| bot.id == id)
        .ok_or(format!("there is no bot called \"{id}\". These are: {}", ids.join(", ")))
}
