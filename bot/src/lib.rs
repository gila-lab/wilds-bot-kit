//! Your bot. The site calls [`choose`] whenever it is your turn to decide something.
//!
//! It starts out looking one step ahead: it takes the tile and the animal that add the most to its map right now. Change
//! anything you like, but keep the `gila_bot::export!` line and the first line of `choose`: the site needs those.

use wilds::*;

gila_bot::export!(choose);

/// What a compass is worth, in points. It is 1 at the end of the game, but until then it can buy something.
const COMPASS: f32 = 2.0;
/// What it is worth that an animal still has an empty tile to go to.
const ROOM: f32 = 0.5;
/// Take a free redraw when the best pair in Basecamp is worth less than this.
const DULL: f32 = 4.0;

/// Decide what to do. Return one of `game.legal_actions()`.
///
/// * `game`: everything there is to know about the game. Clone it to try things out.
/// * `me`: your seat. `game.maps[me]` is your map.
/// * `rng`: random numbers, if you want any.
pub fn choose(game: &State, me: usize, _rng: &mut Rng) -> Action {
    let legal = game.legal_actions();
    let now = worth(game, &game.maps[me]);
    match game.phase {
        Phase::Pick => pick(game, me, &legal, now),
        Phase::PlaceTile => best(&legal, |action| worth(game, &after(game, me, action)) - now).0,
        Phase::PlaceAnimal => {
            best(&legal, |action| match action {
                Action::SendBack => 0.0,
                _ => worth(game, &after(game, me, action)) - now + earned(game, me, action),
            })
            .0
        }
        Phase::Draw | Phase::Over => unreachable!("there is nothing to decide"),
    }
}

/// Basecamp: pick a tile and an animal, or have animals redrawn first.
fn pick(game: &State, me: usize, legal: &[Action], now: f32) -> Action {
    // How much each tile and each animal would add to my map, each in its best place.
    let map = &game.maps[me];
    let before = habitats(map);
    let tiles = game.tiles.map(|tile| {
        let tile = tile.expect("Basecamp is full");
        let spaces = map.spaces();
        let places = spaces.iter().flat_map(|&at| (0..6).map(move |rotation| (at, rotation)));
        let values = places.map(|(at, rotation)| {
            let mut map = map.clone();
            map.place(at, tile, rotation);
            habitats(&map) - before
        });
        values.fold(f32::NEG_INFINITY, f32::max)
    });
    let animals = game.animals.map(|animal| {
        let animal = animal.expect("Basecamp is full");
        let places = (0..map.tiles.len()).filter(|&tile| map.can_take(tile, animal));
        let values = places.map(|tile| {
            let mut map = map.clone();
            map.tiles[tile].animal = Some(animal);
            worth(game, &map) - now + if map.tiles[tile].tile.compass { COMPASS } else { 0.0 }
        });
        values.fold(0.0, f32::max) // or send it back
    });
    let (action, value) = best(legal, |action| match action {
        Action::Pick { tile, animal, compass } => {
            tiles[tile as usize] + animals[animal as usize] - if compass { COMPASS } else { 0.0 }
        }
        _ => f32::NEG_INFINITY,
    });
    if value < DULL && legal.contains(&Action::FreeRedraw) { Action::FreeRedraw } else { action }
}

/// The action with the highest value, and that value.
fn best(legal: &[Action], value: impl Fn(Action) -> f32) -> (Action, f32) {
    let values = legal.iter().map(|&action| (action, value(action)));
    values.reduce(|best, next| if next.1 > best.1 { next } else { best }).expect("there is always something to do")
}

/// My map after one of my actions.
fn after(game: &State, me: usize, action: Action) -> Map {
    let mut next = game.clone();
    next.apply(action);
    next.maps.swap_remove(me)
}

/// What an animal earns besides its points.
fn earned(game: &State, me: usize, action: Action) -> f32 {
    match action {
        Action::PlaceAnimal { tile } if game.maps[me].tiles[tile as usize].tile.compass => COMPASS,
        _ => 0.0,
    }
}

/// Roughly how good a map is, in points.
fn worth(game: &State, map: &Map) -> f32 {
    let animals: u16 = animal_points(map, &game.cards).iter().sum();
    let has_room = |animal: &&Animal| (0..map.tiles.len()).any(|tile| map.can_take(tile, **animal));
    animals as f32 + habitats(map) + ROOM * ANIMALS.iter().filter(has_room).count() as f32
}

/// The sizes of the largest areas, together.
fn habitats(map: &Map) -> f32 {
    largest_habitats(map).iter().sum::<u16>() as f32
}
