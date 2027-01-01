//! One game between one bot and copies of another.

use crate::Bot;
use gila_bot::game::{Game, Setup, Table as _, Waiting};
use gila_bot::rules::{Rng, State, Table};
use gila_bot::{Answer, Input, ask as ask_bot};
use std::fmt;
use std::str::FromStr;
use std::time::{Duration, Instant};

/// Everything needed to play the same game again. Written like `3e-starter-17-2`: 3 players with the Expanded bag (`b` without), against "starter", game 17,
/// the bot in seat 2.
#[derive(Clone, PartialEq, Debug)]
pub struct GameId {
    pub table: Table,
    pub opponent: String,
    pub number: u64,
    pub seat: usize,
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-{}-{}-{}", self.table.code(), self.opponent, self.number, self.seat)
    }
}

impl FromStr for GameId {
    type Err = String;
    fn from_str(text: &str) -> Result<GameId, String> {
        let read = || {
            let [table, opponent, number, seat] = text.split('-').collect::<Vec<_>>().try_into().ok()?;
            let table = Table::read(table)?;
            let seat = seat.parse().ok().filter(|&seat| seat < table.players())?;
            Some(GameId { table, opponent: opponent.into(), number: number.parse().ok()?, seat })
        };
        read().ok_or(format!("\"{text}\" isn't a game. They look like 3e-starter-17-2"))
    }
}

/// A finished game.
pub struct Played {
    pub won: bool,
    /// How often the bot had to decide something, how long that took altogether, and how long the slowest took.
    pub moves: u32,
    pub time: Duration,
    pub slowest: Duration,
}

/// A bot broke the rules.
#[derive(Debug)]
pub struct Trouble {
    pub what: String,
    /// What the bot was asked.
    pub input: Input,
}

/// Play a game. `ask` gets the question the site would send, and the game it describes. `watch` hears about everything
/// that happens, before it does: a seat's action, or without a seat what is drawn.
pub fn play(
    id: &GameId,
    opponent: &Bot,
    mut ask: impl FnMut(&Input, &State) -> Result<Answer, String>,
    mut watch: impl FnMut(&State, Option<usize>, u32),
) -> Result<Played, Trouble> {
    // What is drawn and the bots' random numbers come from the game's number, and not from the seat: every seat gets to
    // play the same game.
    let mut seeds = Rng::new(id.number);
    let mut luck = Rng::new(seeds.next_u64());
    let setup = State::deal(id.table, &mut luck);
    let mut game = State::start(&setup, id.seat).expect("the arena deals games that exist");
    let mut events = Vec::new();
    let mut played = Played { won: false, moves: 0, time: Duration::ZERO, slowest: Duration::ZERO };

    // Ask a seat for one action.
    let mut decide = |now: &State, setup: &Setup, events: &[u32], turn: Option<&[u32]>, seat: usize, seed: u64| {
        let legal = now.legal_numbers();
        let other = seat != id.seat;
        if other && !State::SECRETS {
            let action = State::number((opponent.choose)(now, seat, &mut Rng::new(seed)));
            return Ok(Answer { action, words: None });
        }
        let (setup, events) = now.told(setup, events, seat);
        let input = Input { setup, seat, seed, events, turn: turn.map(<[u32]>::to_vec), legal };
        // Nobody sees more than the site would tell them.
        let seen = State::SECRETS.then(|| input.state().expect("the arena plays by the rules"));
        let seen = seen.as_ref().unwrap_or(now);
        if other {
            return Ok(ask_bot(opponent.choose, seen, &input));
        }
        let start = Instant::now();
        let answer = ask(&input, seen);
        let time = start.elapsed();
        played.moves += 1;
        played.time += time;
        played.slowest = played.slowest.max(time);
        match answer {
            Ok(answer) if input.legal.contains(&answer.action) => match &answer.words {
                Some(words) => match now.clone().hear(words) {
                    Ok(()) => Ok(answer),
                    Err(what) => Err(Trouble { what, input }),
                },
                None => Ok(answer),
            },
            Ok(Answer { action, .. }) => {
                let what = format!("answered {action}, which isn't one of the legal actions {:?}", input.legal);
                Err(Trouble { what, input })
            }
            Err(what) => Err(Trouble { what, input }),
        }
    };

    let hear = |game: &mut State, answer: &Answer| {
        if let Some(words) = &answer.words {
            game.hear(words).expect("they were fine before");
        }
    };
    loop {
        match game.waiting() {
            Waiting::Over => break,
            Waiting::Chance => {
                let before = game.clone();
                let what = game.draw_any(&mut luck);
                watch(&before, None, what);
                events.push(what);
            }
            Waiting::For(seat) => {
                let answer = decide(&game, &setup, &events, None, seat, seeds.next_u64())?;
                hear(&mut game, &answer);
                watch(&game, Some(seat), answer.action);
                game.act(answer.action).expect("it is legal");
                events.push(answer.action);
            }
            Waiting::Together(seats) => {
                // Everybody decides before anybody sees.
                let mut answers = Vec::new();
                for &seat in &seats {
                    let mut own = game.clone();
                    own.go_to(seat);
                    let mut turn = Vec::new();
                    loop {
                        let answer = decide(&own, &setup, &events, Some(&turn), seat, seeds.next_u64())?;
                        let action = answer.action;
                        turn.push(action);
                        answers.push((seat, answer.clone()));
                        if own.ends_turn(action) {
                            break;
                        }
                        hear(&mut own, &answer);
                        own.act(action).expect("it is legal");
                    }
                }
                for (seat, answer) in answers {
                    hear(&mut game, &answer);
                    watch(&game, Some(seat), answer.action);
                    game.act(answer.action).expect("it is legal");
                    events.push(answer.action);
                }
            }
        }
    }
    played.won = game.won(id.seat);
    Ok(played)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_read_back() {
        for table in State::usual_tables() {
            let id = GameId { table, opponent: "random".into(), number: 17, seat: table.players() - 1 };
            assert_eq!(id.to_string().parse::<GameId>().unwrap(), id);
            let no_such_seat = GameId { seat: table.players(), ..id };
            assert!(no_such_seat.to_string().parse::<GameId>().is_err());
        }
        assert_eq!("3e-starter-17-2".parse::<GameId>().unwrap().to_string(), "3e-starter-17-2");
        for text in ["", "3e-starter-17-2-1", "9x9-random-1-0", "random-0-1"] {
            assert!(text.parse::<GameId>().is_err(), "{text}");
        }
    }
}
