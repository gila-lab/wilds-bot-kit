# Make a bot for Wilds

Wilds is a game of hexagonal tiles and five animals that you can play against people and bots at
[games.gilalab.dev](https://games.gilalab.dev). Some of
the bots are **community bots**: made by players. This kit is for making your own. You write one Rust function that picks a
move, and the kit turns it into one file that the site can run.

You don't need to know much Rust. The bot you start with already plays whole games by simple rules, and you change it from
there. New to the game? Read [the rules](RULES.md), or
[learn them on a real board](https://games.gilalab.dev/wilds/learn/).

## Start

1. Install Rust with [rustup](https://rustup.rs). The kit installs anything else it needs by itself.
2. On GitHub, press **Use this template** → **Create a new repository**. Choose **Private** if you don't want
   everyone to see your code. Then clone your copy and open a terminal in its folder.
3. See how the bot does:

   ```sh
   cargo arena
   ```

   It plays against the bot as it came with the kit, and against random moves. At first the two are the same, so your bot wins
   exactly its even share.
4. Open [`bot/src/lib.rs`](bot/src/lib.rs) and change something. Try `ROOM` at 0.0 (it stops caring whether animals have
   somewhere to go), then 2.0, and run `cargo arena` after each.
5. Give your bot a name in [`bot/bot.json`](bot/bot.json).
6. Build the bot file and check it:

   ```sh
   cargo check-bot
   ```

   This plays a few games with the real file, and says where it is: `out/bot.wasm`.
7. Push your changes. GitHub tests your bot, builds it, and puts the file in your repository's latest **release**. That
   takes a few minutes; the **Actions** tab shows how far it is.
8. Open the [Make a bot](https://games.gilalab.dev/bots/make/) page, press **Connect GitHub**, pick your repository, and play
   against your bot. Is your repository private? [See below](#a-private-repository).

In a hurry? You can load `out/bot.wasm` on that page at any time, without pushing. It stays on your computer.

## Your function

```rust
pub fn choose(game: &State, me: usize, rng: &mut Rng) -> Action
```

The site calls it each time your bot has something to decide. Return one of `game.legal_actions()`.

* `game` has everything: everyone's maps, Basecamp, and what is left in the bag. Wilds hides nothing but the order in which
  tiles and animals come out of the bag.
* `me` is your seat, so your map is `game.maps[me]`.
* `rng` is for random numbers.

A turn is three decisions, and `choose` is called for each: pick a tile and an animal, place the tile, place the animal.

Some things you can do with a `State`:

```rust
let mut next = game.clone();              // try something out
next.apply(Action::SendBack);             // do an action for whoever's turn it is
next.current                              // whose turn it is now
next.phase                                // Pick, PlaceTile, PlaceAnimal, Draw or Over
next.is_draw()                            // is something coming out of the bag? Then call one of these:
next.draw_random(rng);                    //   at random
next.draw(Drawn::Animal(Animal::Elk));    //   or this
next.draw_outcomes()                      //   (everything it can be, and how many of each there are)
game.maps[me].spaces()                    // where a tile can go
game.scores()[me].total()                 // my points if the game ended now
animal_points(&game.maps[me], &game.cards)  // for each animal
largest_habitats(&game.maps[me])          // the size of my largest area of each habitat
```

`cargo doc --open -p wilds` shows the rest.

### Actions

| In Rust | Action |
|---|---|
| `FreeRedraw` | Three animals in Basecamp are the same: draw new ones, once in a turn |
| `Redraw { places }` | Pay a compass to draw new animals. `places` has a bit for each place: 5 is the first and the third |
| `Pick { tile, animal, compass }` | Take the tile and the animal at these places, 0 to 3. If the places differ it costs a compass |
| `PlaceTile { space, rotation }` | `space` is a place in `map.spaces()`, `rotation` how many sixths to turn it clockwise |
| `PlaceAnimal { tile }` | `tile` is a place in `map.tiles` |
| `SendBack` | Put the animal back in the bag |

`action.number()` is its number on the site.

### Scoring cards

`game.cards` says how each animal scores in this game. There are 42 cards for single animals and two for all five together, and
your bot has to play with any of them. `animal_points` knows them all, and [the rules](RULES.md#scoring-cards) list them.

## Ideas

* **Look ahead.** The bot only sees what an action gives now. A lone bear is worth nothing with card A, but it is half a pair.
* **Play it out.** Clone the game, play random moves to the end, look at `scores()`, and do that many times for each action.
* **Look at the others.** They want tiles and animals from the same Basecamp, and the largest habitats score against theirs.
* **Use compasses** before the game ends: a mixed pair is often worth more than the point they give.

## Testing

```sh
cargo arena --players 3 --games 5000      # more games, so a smaller margin of error (±)
cargo arena --vs random                  # against another bot
cargo arena --repeat 3e-starter-17-2        # play one game again and see every move
```

If your bot crashes or tries something illegal, the arena stops and tells you how to see that game again.

An older version of your bot is a good opponent. Copy `bot/src/lib.rs` to `tools/arena/src/old.rs`, take the
`gila_bot::export!` line out of the copy, add `mod old;` to `tools/arena/src/lib.rs`, and add this to the list in
[`tools/arena/src/bots.rs`](tools/arena/src/bots.rs):

```rust
Bot { id: "old", choose: crate::old::choose, json: None },
```

Then `cargo arena --vs old` says whether your changes helped.

## Good to know

* **Be quick.** You may take as long as you like for a move, but people are waiting for it. Under a second feels good. After a
  minute they can let one of the site's simplest bots take over.
* **There is no clock.** A bot can't tell the time, so limit the work by counting it. That way
  your bot is equally strong on a slow phone.
* **You may be restarted at any time.** Remembering things between moves is fine if it only makes your bot faster. It has to
  play just as well when it starts in the middle of a game.
* **Take all randomness from `rng`.** The site gives it a new seed for every move.
* **A crash or an illegal action** hands the rest of the game to one of the site's simplest bots, and the game doesn't count for ratings.
* **Other crates are fine** as long as they want nothing from outside: no clock, files, network, threads, or random numbers
  from the system. `cargo check-bot` tells you when one does.
* The bot file can be up to 8 MB.
* **Your bot gets 256 MB of memory.** If it asks for more, it doesn't get it and usually crashes, and one of the site's simplest bots takes over.

## bot.json

| Field | What it is |
|---|---|
| `api` | Always 1 |
| `game` | Always `"wilds"` |
| `name` | 2 to 16 characters: letters, digits, spaces, apostrophes, dots and hyphens. No two bots have the same name, and you can't change it later |
| `about` | A line about your bot, up to 140 characters |
| `supports.players` | The table sizes it plays at, some of `[2, 3, 4]` |
| `supports.expandedBag` | `[false]` for only without the Expanded bag, `[true]` for only with it, `[false, true]` for both |

You can start with one table size and add more later.

## Putting it on the site

All of this is on the [Make a bot](https://games.gilalab.dev/bots/make/) page.

1. **Load it.** Connect GitHub and pick your repository from the list. The site fetches the bot from its latest release.
2. **Try it.** Play some games, or watch it play.
3. **Rate it.** The page plays your bot against the site's own bots, in your browser, until its rating is settled. This can take
   hours if your bot thinks for long. Until it is settled, games against your bot don't change anyone's rating.
4. **Submit it.** You can add a picture. A person looks at every new bot before others can play it. Then people find it under
   **Community bots**, with your name and a link to your repository if that is public.

**To update your bot,** push to your main branch and wait for GitHub to build it. Then press **Refresh from GitHub** next to
your bot on the same page. The new version is live at once. The name stays, and the rating is unsettled until you rate the
bot again.

You can change the bot's description, picture and repository there at any time, without a new version.

### When the site can't find your bot

* **No release yet.** Open the **Actions** tab. If the last run is red, open it to see what failed. If there are no runs, press
  the button there that turns Actions on. A release only comes from your main branch.
* **It gets an old version.** A build that fails makes no release, so the one before stays the latest. The **Actions** tab again.
* **Your copy is older than this workflow.** Copy [`.github/workflows/check.yml`](.github/workflows/check.yml) from the kit
  into it.

## A private repository

Every bot on the site has a GitHub repository that you can push to, and yours can be private. On the
[Make a bot](https://games.gilalab.dev/bots/make/) page, connect GitHub and add the site's app to that repository. It can read
the repositories you pick and no others, and it can't change anything. The site then fetches your bot from the latest release, as
it does from a public repository.

**The site's admins can see the code of a bot you submit, also in a private repository.** If you want to publish a bot without
that, [contact us](https://games.gilalab.dev/feedback/) directly.

Also good to know:

* Only you and the site's admins can see the address of a private repository. If a public one turns private, the site takes its
  link away.
* The site sends the compiled file to the browser of anyone who plays your bot. They could copy it and run it elsewhere.
* To take the access away, press **Disconnect** on that page, and remove the app in your GitHub settings under **Applications**.
  Your bot stays on the site, but gets no new versions from there.
* A fork of a public repository is always public. Use **Use this template** to make your copy, not **Fork**.

## What's in here

| Folder | What it is |
|---|---|
| `bot/` | Your bot. The only folder you need to change |
| `wilds/` | The rules, and the list of tiles |
| `gila-bot/` | What turns a bot into a file for the site |
| `tools/` | `cargo arena` and `cargo check-bot` |

On every push, [a workflow](.github/workflows/check.yml) tests your bot and builds the file. On your main branch it also makes
a release, named after the commit it was built from.

The kit is under the [MIT licence](LICENSE): do what you like with it.
