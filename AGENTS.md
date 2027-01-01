# For AI helpers

This repository makes a bot for the board game Wilds. It compiles to one WebAssembly file that games.gilalab.dev runs. Read
`README.md` for the whole picture and `RULES.md` for the game.

## Where things are

* `bot/src/lib.rs`: the bot. **`choose` is the function to edit**, and usually this is the only file to change. Keep its
  signature and the `gila_bot::export!(choose);` line. Helper functions and more modules are fine.
* `bot/bot.json`: the bot's name, and the tables it supports. The build fails with a message if something is wrong in it.
* `wilds/src/`: the rules (`state.rs`), maps (`map.rs`), scoring cards (`scoring.rs`), the tiles (`tiles.rs`), random numbers.
  Don't change the rules: the site plays by them, and `gila-bot/tests` checks them against real games.
* `tools/arena/src/bots/starter.rs`: the bot as it came with the kit, to compare with. Leave it as it is.
* `gila-bot/`, `tools/`: the interface with the site, and the commands below. Leave these alone, except the list of
  opponents in `tools/arena/src/bots.rs`.

## Commands

* `cargo arena`: how often the bot wins, with a margin of error. `--players 3`, `--games 5000`, `--vs random`, and
  `--repeat ID` to print one game.
* `cargo check-bot`: builds `out/bot.wasm`, checks it as the site does, and plays games with it. Run it before saying a bot is
  done.
* Pushing to the main branch builds the file on GitHub and puts it in the latest release (`.github/workflows/check.yml`). The
  site fetches it from there, so leave the release's name (`bot-` and the commit) and the file's (`bot.wasm`) as they are.
* `cargo test --workspace`: the rules, the interface, and one game per table for every bot.

## Rules for the bot

* The WebAssembly file **imports nothing**. No clock (`Instant`, `SystemTime`), files, network, threads, `wasm-bindgen`, or
  crates that use `getrandom`. Take random numbers only from `rng`.
* Return one of `game.legal_actions()`. A panic or anything else loses the seat to one of the site's simplest bots.
* Limit work by counting it (playouts, nodes, depth), never by time.
* The bot may be restarted before any move. Statics may only make it faster, never change how well it plays.
* The file is at most 8 MB.

When comparing two versions, look at the margin of error: a change smaller than it proves nothing. Play more games.
