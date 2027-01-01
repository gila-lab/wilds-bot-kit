//! `cargo arena`: plays a bot against others at every table it supports, and says how often it wins.

use arena::{Bot, GameId, OPPONENTS, Played, Stats, find, play};
use gila_bot::game::{Game, Table as _};
use gila_bot::rules::{State, Table};
use gila_bot::{Input, ask as ask_bot};
use std::io::{IsTerminal, Write, stderr};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

const HELP: &str = "\
Plays your bot against others at every table it supports, and says how often it wins.

  cargo arena                       your bot against the bot as it came and against random moves
  cargo arena random               another bot (see tools/arena/src/bots.rs)
  cargo arena --games 5000          more games, for a smaller margin of error (400 if you don't say)
  cargo arena --players 3           only tables of 3
  cargo arena --vs random          only against this bot
  cargo arena --threads 2           use less of your computer
  cargo arena --repeat 3e-starter-17-2    play one game again and print every move
";

struct Options {
    bot: &'static Bot,
    opponents: Vec<&'static Bot>,
    games: usize,
    players: Option<usize>,
    threads: usize,
    repeat: Option<GameId>,
}

impl Options {
    fn read() -> Result<Options, String> {
        let mut options = Options {
            bot: find("bot")?,
            opponents: OPPONENTS.iter().map(|id| find(id)).collect::<Result<_, _>>()?,
            games: 400,
            players: None,
            threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
            repeat: None,
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            let number =
                |text: String| text.parse().ok().filter(|&n| n > 0).ok_or(format!("\"{text}\" isn't a number"));
            match arg.as_str() {
                "--games" => options.games = number(value()?)?,
                "--players" => options.players = Some(number(value()?)?),
                "--threads" => options.threads = number(value()?)?,
                "--vs" => options.opponents = vec![find(&value()?)?],
                "--repeat" => options.repeat = Some(value()?.parse()?),
                "--help" | "-h" => return Err(HELP.into()),
                id if !id.starts_with('-') => options.bot = find(id)?,
                _ => return Err(format!("{arg} isn't an option.\n\n{HELP}")),
            }
        }
        Ok(options)
    }
}

fn main() -> ExitCode {
    match Options::read().and_then(|options| if options.repeat.is_some() { repeat(&options) } else { arena(&options) })
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn arena(options: &Options) -> Result<(), String> {
    let mut tables = options.bot.tables()?;
    tables.retain(|table| options.players.is_none_or(|n| n == table.players()));
    if tables.is_empty() {
        return Err("The bot doesn't support that number of players (see its bot.json).".into());
    }
    println!("Games won by \"{}\". \"Even\" is what a bot as good as its opponents would win.", options.bot.id);
    if State::TEAMS {
        println!("It depends on the sides, so \"Even\" is how often the opponents win from the bot's seats.");
    }
    println!();
    print!("{:28}", "");
    if !State::TEAMS {
        print!("{:>5}", "Even");
    }
    for opponent in &options.opponents {
        print!("{:>18}", format!("vs {}", opponent.id));
        if State::TEAMS {
            print!("{:>7}", "Even");
        }
    }
    println!("{:>12}{:>12}", "Per move", "Slowest");
    let mut slowest = (Duration::ZERO, String::new());
    for table in tables {
        let mut row = format!("{:28}", table.to_string());
        if !State::TEAMS {
            row += &format!("{:>4.0}%", 100.0 / table.players() as f64);
        }
        let mut times = Vec::new();
        for opponent in &options.opponents {
            let stats = match_up(options, options.bot, table, opponent)?;
            let (wins, margin) = stats.wins();
            row += &format!("{:>18}", format!("{wins:.1}% ± {margin:.1}"));
            if State::TEAMS {
                row += &format!("{:>6.0}%", match_up(options, opponent, table, opponent)?.wins().0);
            }
            times.push(stats.time_per_move());
            slowest = slowest.max(stats.slowest.clone());
            times.push(stats.slowest.0);
        }
        let per_move = times.iter().step_by(2).sum::<Duration>() / options.opponents.len() as u32;
        let slow = times.iter().skip(1).step_by(2).max().copied().unwrap_or_default();
        println!("{row}{:>12}{:>12}", format!("{per_move:.1?}"), format!("{slow:.1?}"));
    }
    let who = if options.bot.id == "bot" { String::new() } else { format!("{} ", options.bot.id) };
    println!("\nThe slowest move, {:.1?}, was in game {}.", slowest.0, slowest.1);
    println!("See it with: cargo arena {who}--repeat {}", slowest.1);
    Ok(())
}

/// Play enough deals at one table against one opponent.
fn match_up(options: &Options, bot: &Bot, table: Table, opponent: &Bot) -> Result<Stats, String> {
    let deals = options.games.div_ceil(table.players());
    let stats = Mutex::new(Stats::default());
    let trouble = Mutex::new(None);
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let playing: Vec<Mutex<Option<(Instant, String)>>> = (0..options.threads).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        let watcher = scope.spawn(|| watch(&stop, &next, deals, &playing));
        let workers: Vec<_> = playing
            .iter()
            .map(|now_playing| {
                let work = || {
                    while !stop.load(Relaxed) {
                        let number = next.fetch_add(1, Relaxed);
                        if number >= deals {
                            break;
                        }
                        let mut deal = Vec::new();
                        for seat in 0..table.players() {
                            let id = GameId { table, opponent: opponent.id.into(), number: number as u64, seat };
                            *now_playing.lock().unwrap() = Some((Instant::now(), id.to_string()));
                            match one_game(bot, opponent, &id) {
                                Ok(played) => deal.push((played, id.to_string())),
                                Err(what) => {
                                    stop.store(true, Relaxed);
                                    trouble.lock().unwrap().get_or_insert((id, what));
                                    return;
                                }
                            }
                        }
                        stats.lock().unwrap().add(&deal);
                    }
                    *now_playing.lock().unwrap() = None;
                };
                scope.spawn(work)
            })
            .collect();
        for worker in workers {
            worker.join().expect("the arena itself doesn't panic");
        }
        stop.store(true, Relaxed);
        watcher.thread().unpark();
    });
    match trouble.into_inner().unwrap() {
        None => Ok(stats.into_inner().unwrap()),
        Some((id, what)) => {
            let who = if bot.id == "bot" { String::new() } else { format!("{} ", bot.id) };
            Err(format!("\n\nThe bot {what}\nSee the game with: cargo arena {who}--repeat {id}"))
        }
    }
}

fn one_game(bot: &Bot, opponent: &Bot, id: &GameId) -> Result<Played, String> {
    let ask = |input: &Input, game: &State| Ok(ask_bot(bot.choose, game, input));
    let played = catch_unwind(AssertUnwindSafe(|| play(id, opponent, ask, |_, _, _| {})));
    match played {
        Ok(result) => result.map_err(|trouble| trouble.what),
        Err(_) => Err("crashed (its message is above).".into()),
    }
}

/// Show progress, and name games that take very long: the bot may be stuck.
fn watch(stop: &AtomicBool, next: &AtomicUsize, deals: usize, playing: &[Mutex<Option<(Instant, String)>>]) {
    let start = Instant::now();
    let mut named = Vec::new();
    let mut said_slow = false;
    loop {
        std::thread::park_timeout(Duration::from_millis(500));
        if stop.load(Relaxed) {
            break;
        }
        let done = next.load(Relaxed).saturating_sub(playing.len());
        if stderr().is_terminal() {
            eprint!("\r{}% ", 100 * done / deals);
            let _ = stderr().flush();
        }
        if !said_slow && start.elapsed() > Duration::from_secs(20) && done < deals / 2 {
            said_slow = true;
            eprintln!("\rThis will take a while. Fewer games go faster: cargo arena --games 40");
        }
        for game in playing {
            if let Some((since, id)) = &*game.lock().unwrap()
                && since.elapsed() > Duration::from_secs(60)
                && !named.contains(id)
            {
                eprintln!("\rGame {id} has been going for a minute. Is the bot stuck? Look with: --repeat {id}");
                named.push(id.clone());
            }
        }
    }
    if stderr().is_terminal() {
        eprint!("\r     \r");
    }
}

/// Play one game and print it. A crash isn't caught here, so `RUST_BACKTRACE=1` shows where it happened.
fn repeat(options: &Options) -> Result<(), String> {
    let id = options.repeat.as_ref().expect("asked to repeat a game");
    let opponent = find(&id.opponent)?;
    let name = |seat| if seat == id.seat { options.bot.id } else { opponent.id };
    let ask = |input: &Input, game: &State| {
        print!("\n{}", game.describe(&|seat| name(seat).into()));
        let legal: Vec<String> = input.legal.iter().map(|&a| format!("{a} ({})", game.action_text(a))).collect();
        println!("  Asking seat {} ({}): {}", input.seat, name(input.seat), legal.join(", "));
        let start = Instant::now();
        let answer = ask_bot(options.bot.choose, game, input);
        println!("  It answered {} after {:.1?}", answer.action, start.elapsed());
        Ok(answer)
    };
    let mut chapter = None;
    let watch = |game: &State, seat: Option<usize>, what: u32| {
        if game.chapter() != chapter {
            chapter = game.chapter();
            println!("\n=== {} ===", chapter.as_deref().unwrap_or_default());
        }
        match seat {
            Some(seat) => println!("Seat {seat} ({}): {}", name(seat), game.action_text(what)),
            None => println!("{}", game.draw_text(what, &|seat| name(seat).into())),
        }
    };
    let played = play(id, opponent, ask, watch).map_err(|trouble| format!("The bot {}", trouble.what))?;
    println!("\nThe bot {}. Slowest move: {:.1?}", if played.won { "won" } else { "didn't win" }, played.slowest);
    Ok(())
}
