//! What stands between your bot and the site. You don't need to change or read anything here.
//!
//! The site hands a bot the game so far as a line of JSON, and the bot answers with the number of an action.
//! [`export!`] makes the two functions the site calls out of your `choose`, and puts your `bot.json` inside the file.

pub mod game;
mod input;
mod meta;
pub mod rules;

pub use input::Input;
pub use meta::{Meta, check_at_build, check_meta};

use game::Game;
use std::cell::RefCell;

/// The version of the interface between the site and a bot file.
pub const API: u64 = 1;
/// The largest bot file the site takes, in bytes.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Your function: the game, your seat, and random numbers. It returns one of `game.legal_actions()`.
pub type Choose = fn(&rules::State, usize, &mut rules::Rng) -> rules::Action;

/// Makes a bot file out of a `choose` function and the `bot.json` next to `Cargo.toml`.
#[macro_export]
macro_rules! export {
    ($choose:ident) => {
        /// bot.json, for the arena and the check.
        pub const BOT_JSON: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/bot.json"));

        #[cfg(target_arch = "wasm32")]
        mod gila_exports {
            const JSON: &[u8] = super::BOT_JSON.as_bytes();

            #[used]
            #[unsafe(link_section = "gila_bot")]
            static SECTION: [u8; JSON.len()] = *JSON.as_array().unwrap();

            #[unsafe(no_mangle)]
            extern "C" fn gila_alloc(len: usize) -> *mut u8 {
                $crate::alloc(len)
            }

            #[unsafe(no_mangle)]
            extern "C" fn gila_choose(input: *const u8, len: usize) -> u32 {
                // SAFETY: the site wrote `len` bytes at the address `gila_alloc(len)` gave it.
                let input = unsafe { std::slice::from_raw_parts(input, len) };
                $crate::answer(input, super::$choose)
            }
        }
    };
}

/// Room for `len` bytes of input. The next call reuses the room, so nothing piles up during a long game.
pub fn alloc(len: usize) -> *mut u8 {
    thread_local!(static ROOM: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) });
    ROOM.with_borrow_mut(|room| {
        room.resize(len.max(room.len()), 0);
        room.as_mut_ptr()
    })
}

/// What a bot answers: the number of an action, and its words when players write to each other.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Answer {
    pub action: u32,
    pub words: Option<String>,
}

thread_local!(static WORDS: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) });

/// Read the site's question and ask the bot.
pub fn answer(input: &[u8], choose: Choose) -> u32 {
    let input = Input::parse(input).expect("the input is what docs say");
    let game = input.state().expect("the site plays by the same rules");
    let Answer { action, words } = ask(choose, &game, &input);
    let words = words.unwrap_or_default();
    WORDS.set([&(words.len() as u32).to_le_bytes(), words.as_bytes()].concat());
    action
}

/// The words of the last answer: their length in bytes as four bytes, lowest first, and then the words in UTF-8.
pub fn words() -> *const u8 {
    WORDS.with_borrow(|words| words.as_ptr())
}

/// Let a bot decide.
pub fn ask(choose: Choose, game: &rules::State, input: &Input) -> Answer {
    let action = choose(game, input.seat, &mut rules::Rng::new(input.seed));
    Answer { words: rules::State::words(&action), action: rules::State::number(action) }
}
