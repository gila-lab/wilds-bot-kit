//! `cargo check-bot`: builds the bot file, checks it as the site does, and plays some games with it.

mod wasm;

use arena::{GameId, OPPONENTS, find, play};
use gila_bot::game::Table;
use gila_bot::rules::State;
use gila_bot::{Input, Meta};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wasm::BotFile;

const HELP: &str = "\
Builds your bot file, checks it the way the site does, and plays some games with it.

  cargo check-bot                   your bot
  cargo check-bot bot           another one: the name of a package
  cargo check-bot some/file.wasm    a bot file you already have
  cargo check-bot --games 5         play 5 games at each table instead of 1
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("\nNot ready yet: {problem}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut bot = "bot".to_string();
    let mut games = 1;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--games" => games = args.next().and_then(|n| n.parse().ok()).ok_or("--games needs a number")?,
            "--help" | "-h" => {
                print!("{HELP}");
                return Ok(());
            }
            _ if arg.starts_with('-') => return Err(format!("{arg} isn't an option.\n\n{HELP}").into()),
            _ => bot = arg,
        }
    }
    let given = bot.ends_with(".wasm");
    let path = if given { PathBuf::from(&bot) } else { build(&bot)? };
    let bytes = std::fs::read(&path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    let file = BotFile::check(&bytes)?;
    let meta = &file.meta;
    println!("\nThe file is fine: {:.2} MB of at most 8, and it imports nothing.", bytes.len() as f64 / 1048576.0);
    println!("Name:   {}\nAbout:  {}\nTables: {}\n", meta.name, meta.about, tables(meta));
    try_out(&file, games, if given { None } else { Some(&bot) })?;

    println!("\nYour bot is ready: {}\n", path.display());
    println!("Next, push it to GitHub, or load this file at https://games.gilalab.dev/bots/make/ and play against it.");
    if meta.name == "My Bot" {
        println!("Before you submit it, give it a name of its own in bot/bot.json (it is still \"My Bot\").");
    }
    Ok(())
}

fn tables(meta: &Meta) -> String {
    meta.tables.iter().map(|table| table.to_string()).collect::<Vec<_>>().join(" · ")
}

/// Build a package's bot file, and copy it to `out/`, where it is easy to find.
fn build(package: &str) -> Result<PathBuf, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).ok_or("the kit has no root folder")?;
    let target = root.join("target");
    // Keep the name of your home folder out of a file that others download.
    let homes = [std::env::home_dir(), std::env::var_os("CARGO_HOME").map(PathBuf::from)];
    let flags: Vec<String> =
        homes.iter().flatten().map(|home| format!("--remap-path-prefix={}=home", home.display())).collect();
    println!("Building {package}…");
    let status = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()))
        .current_dir(root)
        .args(["build", "--lib", "--profile", "bot", "--target", "wasm32-unknown-unknown", "--package", package])
        .args(["--config", &format!("target.wasm32-unknown-unknown.rustflags={flags:?}")])
        .arg("--target-dir")
        .arg(&target)
        .status()?;
    if !status.success() {
        return Err("it doesn't build (see above).".into());
    }
    let name = format!("{}.wasm", package.replace('-', "_"));
    let out = root.join("out");
    std::fs::create_dir_all(&out)?;
    std::fs::copy(target.join("wasm32-unknown-unknown/bot").join(&name), out.join(&name))?;
    Ok(out.join(name))
}

/// Play games against the bot as it came with the file itself, not with the Rust code it was made from. In every other game the bot
/// is started afresh before each move, as the site may do at any time.
fn try_out(file: &BotFile, games: u64, package: Option<&str>) -> Result<(), Box<dyn Error>> {
    let opponent = find(OPPONENTS[0])?;
    let waiting = watch_for_stuck();
    let (mut played, mut moves, mut time, mut slowest) = (0, 0, Duration::ZERO, Duration::ZERO);
    for &table in &file.meta.tables {
        for number in 0..games {
            let id = GameId { table, opponent: opponent.id.into(), number, seat: played as usize % table.players() };
            let restart = played % 2 == 1;
            let mut running = file.start()?;
            let ask = |input: &Input, _: &State| {
                if restart {
                    running = file.start()?;
                }
                *waiting.lock().unwrap() = Some((Instant::now(), id.to_string()));
                let answer = running.choose(&input.to_json());
                *waiting.lock().unwrap() = None;
                answer
            };
            let game = play(&id, opponent, ask, |_, _, _| {}).map_err(|trouble| {
                let look = match package {
                    Some(bot) => format!(
                        "\nSee the game with: cargo arena {bot} --repeat {id}\nIf it goes well there, the bot wants something \
                         that a bot file can't have: a clock, threads, files, or the system's random numbers."
                    ),
                    None => String::new(),
                };
                let input = trouble.input.to_json();
                format!("in game {id} the bot {}\nIt was asked: {input}{look}", trouble.what)
            })?;
            played += 1;
            moves += game.moves;
            time += game.time;
            slowest = slowest.max(game.slowest);
        }
    }
    println!("Played {played} whole games and {moves} moves with the file, all legal.");
    println!(
        "{:.1?} per move, the slowest {slowest:.1?}. That is in this check, which runs bots slowly:",
        time / moves.max(1)
    );
    println!("in a browser they are several times faster.");
    Ok(())
}

/// Says so once when a move takes more than a minute.
fn watch_for_stuck() -> Arc<Mutex<Option<(Instant, String)>>> {
    let waiting = Arc::new(Mutex::new(None::<(Instant, String)>));
    let watched = Arc::clone(&waiting);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if let Some((since, id)) = &*watched.lock().unwrap()
                && since.elapsed() > Duration::from_secs(60)
            {
                eprintln!("A move in game {id} has taken more than a minute. Is the bot stuck? (Ctrl+C stops this.)");
                return;
            }
        }
    });
    waiting
}
