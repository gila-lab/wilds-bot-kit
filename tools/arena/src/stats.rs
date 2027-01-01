//! Adding up results.

use crate::Played;
use std::time::Duration;

/// The results of many deals. A deal is one game per seat, all with the same luck.
#[derive(Default)]
pub struct Stats {
    /// Each deal's share of games won.
    deals: Vec<f64>,
    games: u32,
    moves: u32,
    time: Duration,
    /// The slowest move, and the game it was in.
    pub slowest: (Duration, String),
}

impl Stats {
    /// Add one deal: the games, and what each is called.
    pub fn add(&mut self, deal: &[(Played, String)]) {
        self.deals.push(deal.iter().filter(|(game, _)| game.won).count() as f64 / deal.len() as f64);
        for (game, id) in deal {
            self.games += 1;
            self.moves += game.moves;
            self.time += game.time;
            if game.slowest > self.slowest.0 {
                self.slowest = (game.slowest, id.clone());
            }
        }
    }

    /// The share of games won, and its margin of error (95%), both in percent.
    pub fn wins(&self) -> (f64, f64) {
        let n = self.deals.len() as f64;
        let mean = self.deals.iter().sum::<f64>() / n;
        // The games of one deal have the same luck, so it is the deals that count as separate tries.
        let variance = self.deals.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
        let margin = if mean == 0.0 || mean == 1.0 || n == 1.0 {
            3.0 / self.games as f64 // it always won or always lost: the rule of three
        } else {
            1.96 * (variance / n).sqrt()
        };
        (100.0 * mean, 100.0 * margin)
    }

    pub fn time_per_move(&self) -> Duration {
        self.time / self.moves.max(1)
    }
}
