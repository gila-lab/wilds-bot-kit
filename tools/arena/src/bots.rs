//! The bots the arena knows. Add your own here: an older version of your bot is a good opponent.

mod starter;

use crate::Bot;

pub const BOTS: &[Bot] = &[
    // Your bot.
    Bot { id: "bot", choose: bot::choose, json: Some(bot::BOT_JSON) },
    // The bot as it came with the kit, and one that does anything at all.
    Bot { id: "starter", choose: starter::choose, json: None },
    Bot { id: "random", choose: |game, _, rng| *rng.pick(&game.legal_actions()), json: None },
];

/// Who a bot plays against if you don't say.
pub const OPPONENTS: [&str; 2] = ["starter", "random"];
