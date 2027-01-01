//! The rules of Wilds for 2 to 4 players, with or without the Expanded bag.
//!
//! [`State`] is one moment of a game. It knows what the player to move may do ([`State::legal_actions`]), what happens
//! when they do it ([`State::apply`]), and what everyone's map is worth ([`State::scores`]). A bot can clone it as often as
//! it likes to try moves out:
//!
//! ```
//! use wilds::*;
//!
//! let mut rng = Rng::new(1);
//! let table = Table { players: 3, expanded_bag: false };
//! let mut game = State::new(&Deal::random(table, &mut rng));
//! while !game.is_over() {
//!     if game.is_draw() {
//!         game.draw_random(&mut rng); // a tile or an animal comes out of the bag
//!     } else {
//!         let action = *rng.pick(&game.legal_actions());
//!         game.apply(action);
//!     }
//! }
//! println!("The winner is seat {}", game.ranking()[0]);
//! ```
//!
//! Nothing here does anything random by itself: whoever holds the `State` decides what is drawn.

mod map;
mod rng;
mod scoring;
mod state;
mod tiles;

pub use map::*;
pub use rng::Rng;
pub use scoring::*;
pub use state::*;
pub use tiles::*;
