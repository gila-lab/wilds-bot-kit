//! Every bot the arena knows, at every table it supports, plays a whole game without breaking the rules.

use arena::{BOTS, GameId, OPPONENTS, find, play};
use gila_bot::game::Table;
use gila_bot::rules::State;
use gila_bot::{Input, ask};

#[test]
fn bots_play_by_the_rules() {
    let opponent = find(OPPONENTS[0]).unwrap();
    for bot in BOTS {
        for table in bot.tables().unwrap() {
            let id = GameId { table, opponent: opponent.id.into(), number: 1, seat: table.players() - 1 };
            let ask = |input: &Input, game: &State| {
                // A bot file knows no more than the question, and that has to come to the same game.
                let question = Input::parse(input.to_json().as_bytes()).unwrap();
                assert_eq!(&question.state().unwrap(), game);
                Ok(ask(bot.choose, game, input))
            };
            if let Err(trouble) = play(&id, opponent, ask, |_, _, _| {}) {
                panic!("{} in game {id}: {}", bot.id, trouble.what);
            }
        }
    }
}
