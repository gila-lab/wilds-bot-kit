//! Whole games recorded with the site's own rules. The kit has to ask the same questions, show a bot the same table and
//! end with the same places.
//!
//! Each line of `games.jsonl` is a game: its settings, every event, what was said (in a game with a chat), the places from
//! first to last and, for every question, four hex digits for its text and four for what the asked seat sees.

use gila_bot::Input;
use gila_bot::game::{Game, Setup, Waiting, numbers};
use gila_bot::rules::State;
use serde_json::Value;

fn check(text: &str) -> String {
    let hash = text.bytes().fold(0x811c_9dc5_u32, |h, byte| (h ^ byte as u32).wrapping_mul(0x0100_0193));
    format!("{:04x}", (hash ^ (hash >> 16)) & 0xffff)
}

#[test]
fn plays_like_the_site() {
    let games = include_str!("games.jsonl");
    for (line, game) in games.lines().enumerate() {
        let Value::Object(game) = serde_json::from_str(game).unwrap() else { panic!("a line is an object") };
        replay(&game).unwrap_or_else(|e| panic!("game {}: {e}", line + 1));
    }
}

fn replay(record: &Setup) -> Result<(), String> {
    let Value::Object(setup) = &record["setup"] else { return Err("no settings".into()) };
    let all: Vec<u32> = numbers(record, "events")?;
    let mut checks = record["checks"].as_str().ok_or("no checks")?;
    let mut expect = |text: &str, what: &str| {
        let (next, rest) = checks.split_at(4);
        checks = rest;
        if check(text) == next { Ok(()) } else { Err(format!("another {what}: {text}")) }
    };

    let mut game = State::start(setup, 0)?;
    // In a game with a chat: everything that will be said.
    for words in record.get("said").and_then(Value::as_array).into_iter().flatten() {
        game.hear(words.as_str().ok_or("words aren't text")?)?;
    }
    let mut done = 0;
    // What the site asks a seat, and what the bot makes of it.
    let mut ask = |game: &State, seat: usize, done: usize, turn: Option<Vec<u32>>| {
        let (setup, events) = game.told(setup, &all[..done], seat);
        let input = Input { setup, seat, seed: 0, events, turn, legal: game.legal_numbers() };
        let text = input.to_json();
        let at = |e: String| format!("after {done} events, seat {seat}: {e}");
        expect(&text, "question").map_err(at)?;
        expect(&game.seen_by(seat).to_string(), "view").map_err(at)?;
        let known = Input::parse(text.as_bytes())?.state().map_err(at)?;
        if known.legal_numbers() != input.legal {
            return Err(at("a bot finds other legal actions".into()));
        }
        if known.seen_by(seat) != game.seen_by(seat) {
            return Err(at("a bot sees something else".into()));
        }
        Ok(())
    };
    loop {
        match game.waiting() {
            Waiting::Over => break,
            Waiting::Chance => {
                game.drawn(all[done])?;
                done += 1;
            }
            Waiting::For(seat) => {
                ask(&game, seat, done, None)?;
                game.act(all[done])?;
                done += 1;
            }
            Waiting::Together(seats) => {
                let mut next = done;
                for seat in seats {
                    let mut own = game.clone();
                    own.go_to(seat);
                    let start = next;
                    loop {
                        ask(&own, seat, done, Some(all[start..next].to_vec()))?;
                        let action = all[next];
                        next += 1;
                        if own.ends_turn(action) {
                            break;
                        }
                        own.act(action)?;
                    }
                }
                for &action in &all[done..next] {
                    game.act(action)?;
                }
                done = next;
            }
        }
    }
    for seat in 0..game.places().len() {
        expect(&game.seen_by(seat).to_string(), "last view")?;
    }
    if done != all.len() || game.places() != numbers::<usize>(record, "places")? {
        return Err(format!("it ends after {done} events with places {:?}", game.places()));
    }
    Ok(())
}
