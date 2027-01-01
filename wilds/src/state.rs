//! One moment of a game, and what can happen next.

use crate::{Animal, BASIC_STARTERS, BASIC_TILES, Card, Map, Rng, STARTERS, Score, TILES, scores};
use std::fmt;

/// How many turns everyone has.
pub const ROUNDS: u8 = 20;

/// What you choose before a game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Table {
    /// 2 to 4.
    pub players: usize,
    /// With 45 more tiles, 5 more starting maps and 7 more of each animal.
    pub expanded_bag: bool,
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} players{}", self.players, if self.expanded_bag { ", Expanded bag" } else { "" })
    }
}

/// How a game starts.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Deal {
    pub table: Table,
    /// How the Bear, Elk, Salmon, Hawk and Fox score.
    pub cards: [Card; 5],
    /// Everyone's starting map, as a place in [`STARTERS`].
    pub starters: Vec<u8>,
    /// What lies in Basecamp at first.
    pub tiles: [u8; 4],
    pub animals: [Animal; 4],
}

impl Deal {
    pub fn random(table: Table, rng: &mut Rng) -> Deal {
        fn some<const N: usize>(rng: &mut Rng, all: usize) -> [u8; N] {
            let mut left: Vec<u8> = (0..all as u8).collect();
            std::array::from_fn(|_| left.swap_remove(rng.below(left.len())))
        }
        let starters: [u8; 4] = some(rng, if table.expanded_bag { STARTERS.len() } else { BASIC_STARTERS });
        let tiles = some(rng, if table.expanded_bag { TILES.len() } else { BASIC_TILES });
        // Usually each animal has a card of its own. One game in ten has one card for all of them.
        let cards = match rng.below(20) {
            0 => [Card::Family; 5],
            1 => [Card::Intermediate; 5],
            _ => crate::ANIMALS.map(|animal| *rng.pick(Card::of(animal))),
        };
        let animals = loop {
            let mut bag = crate::ANIMALS.repeat(table.each_animal() as usize);
            let animals: [Animal; 4] = std::array::from_fn(|_| bag.swap_remove(rng.below(bag.len())));
            if !animals.iter().all(|&animal| animal == animals[0]) {
                break animals;
            }
        };
        Deal { table, cards, starters: starters[..table.players].to_vec(), tiles, animals }
    }
}

impl Table {
    /// How many of each animal there are.
    pub fn each_animal(&self) -> u8 {
        if self.expanded_bag { 27 } else { 20 }
    }
}

/// What a player can do. Each has a number on the site: see [`Action::number`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Three animals in Basecamp are the same: draw new ones, once in a turn.
    FreeRedraw,
    /// Pay a compass to draw new animals for some places in Basecamp: bit 0 is the first place.
    Redraw { places: u8 },
    /// Take a tile and an animal from Basecamp. From two different places it costs a compass, and then `compass` is true.
    /// (You can also pay one for a pair from the same place, but why would you?)
    Pick { tile: u8, animal: u8, compass: bool },
    /// Put the tile you took on your map: `space` is a place in [`Map::spaces`].
    PlaceTile { space: u8, rotation: u8 },
    /// Put the animal you took on a tile: a place in [`Map::tiles`].
    PlaceAnimal { tile: u8 },
    /// Put the animal you took back in the bag.
    SendBack,
}

impl Action {
    pub fn number(self) -> u32 {
        match self {
            Action::FreeRedraw => 0,
            Action::Redraw { places } => 1 | (places as u32) << 4,
            Action::Pick { tile, animal, compass } => {
                2 | (tile as u32) << 4 | (animal as u32) << 6 | (compass as u32) << 8
            }
            Action::PlaceTile { space, rotation } => 3 | (space as u32) << 4 | (rotation as u32) << 12,
            Action::PlaceAnimal { tile } => 4 | (tile as u32) << 4,
            Action::SendBack => 5,
        }
    }
    pub fn from_number(number: u32) -> Option<Action> {
        let bits = |from: u32, count: u32| (number >> from & ((1 << count) - 1)) as u8;
        let action = match number & 15 {
            0 => Action::FreeRedraw,
            1 => Action::Redraw { places: bits(4, 4) },
            2 => Action::Pick { tile: bits(4, 2), animal: bits(6, 2), compass: bits(8, 1) == 1 },
            3 => Action::PlaceTile { space: bits(4, 8), rotation: bits(12, 3) },
            4 => Action::PlaceAnimal { tile: bits(4, 8) },
            5 => Action::SendBack,
            _ => return None,
        };
        (action.number() == number).then_some(action)
    }
}

/// What has to happen now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// The player picks a tile and an animal from Basecamp, or has animals redrawn first.
    Pick,
    PlaceTile,
    PlaceAnimal,
    /// Something comes out of the bag into Basecamp.
    Draw,
    Over,
}

/// Something that came out of the bag.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drawn {
    Tile(u8),
    Animal(Animal),
}

/// A game in progress. All of it is known to everyone.
#[derive(Clone, PartialEq, Debug)]
pub struct State {
    pub table: Table,
    /// How the Bear, Elk, Salmon, Hawk and Fox score.
    pub cards: [Card; 5],
    /// One for each seat, and so are the `compasses`.
    pub maps: Vec<Map>,
    pub compasses: Vec<u8>,
    /// The four places of Basecamp, each with a tile and an animal. Empty ones are about to be filled.
    pub tiles: [Option<u8>; 4],
    pub animals: [Option<Animal>; 4],
    /// How many of each animal are in the bag.
    pub bag: [u8; 5],
    /// Whether a tile hasn't come up yet. Not all of these will: see `tiles_left`.
    pub unseen: [bool; TILES.len()],
    /// How many more tiles come up in this game.
    pub tiles_left: u8,
    pub phase: Phase,
    /// Whose turn it is.
    pub current: usize,
    /// 1 to 20.
    pub round: u8,
    /// Whether this turn's free redraw is used up.
    pub redrawn: bool,
    /// What the player has taken and not placed yet.
    pub tile: Option<u8>,
    pub animal: Option<Animal>,
    /// Places of Basecamp to fill, first these.
    empty_tiles: Vec<u8>,
    empty_animals: Vec<u8>,
    /// Animals that go back in the bag after the draw.
    set_aside: Vec<Animal>,
    turn_done: bool,
}

impl State {
    pub fn new(deal: &Deal) -> State {
        let Table { players, expanded_bag } = deal.table;
        let all = if expanded_bag { TILES.len() } else { BASIC_TILES };
        let mut bag = [deal.table.each_animal(); 5];
        for animal in deal.animals {
            bag[animal as usize] -= 1;
        }
        State {
            table: deal.table,
            cards: deal.cards,
            maps: deal.starters.iter().map(|&starter| Map::new(starter as usize)).collect(),
            compasses: vec![0; players],
            tiles: deal.tiles.map(Some),
            animals: deal.animals.map(Some),
            bag,
            unseen: std::array::from_fn(|i| i < all && !deal.tiles.contains(&(i as u8))),
            tiles_left: 20 * players as u8 - 1,
            phase: Phase::Pick,
            current: 0,
            round: 1,
            redrawn: false,
            tile: None,
            animal: None,
            empty_tiles: Vec::new(),
            empty_animals: Vec::new(),
            set_aside: Vec::new(),
            turn_done: false,
        }
    }

    pub fn num_players(&self) -> usize {
        self.table.players
    }
    pub fn is_over(&self) -> bool {
        self.phase == Phase::Over
    }
    /// Whether something is being drawn from the bag. Then nobody has an action, and it is time for [`State::draw`].
    pub fn is_draw(&self) -> bool {
        self.phase == Phase::Draw
    }

    /// The animal that lies three times in Basecamp.
    fn three_alike(&self) -> Option<Animal> {
        let count = |animal| self.animals.iter().filter(|&&other| other == Some(animal)).count();
        crate::ANIMALS.into_iter().find(|&animal| count(animal) == 3)
    }

    /// Everything the player to move may do.
    pub fn legal_actions(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        let map = &self.maps[self.current];
        match self.phase {
            Phase::Pick => {
                let compass = self.compasses[self.current] > 0;
                if !self.redrawn && self.three_alike().is_some() {
                    actions.push(Action::FreeRedraw);
                }
                if compass {
                    actions.extend((1..16).map(|places| Action::Redraw { places }));
                }
                let tiles = || (0..4).filter(|&i| self.tiles[i as usize].is_some());
                actions.extend(tiles().map(|i| Action::Pick { tile: i, animal: i, compass: false }));
                if compass {
                    for tile in tiles() {
                        actions.extend((0..4).map(|animal| Action::Pick { tile, animal, compass: true }));
                    }
                }
            }
            Phase::PlaceTile => {
                for space in 0..map.spaces().len() as u8 {
                    actions.extend((0..6).map(|rotation| Action::PlaceTile { space, rotation }));
                }
            }
            Phase::PlaceAnimal => {
                let animal = self.animal.expect("there is an animal to place");
                let tiles = (0..map.tiles.len()).filter(|&tile| map.can_take(tile, animal));
                actions.extend(tiles.map(|tile| Action::PlaceAnimal { tile: tile as u8 }));
                actions.push(Action::SendBack);
            }
            Phase::Draw | Phase::Over => {}
        }
        actions
    }

    /// Do an action for the player to move. Panics if it isn't legal.
    pub fn apply(&mut self, action: Action) {
        let me = self.current;
        match (self.phase, action) {
            (Phase::Pick, Action::FreeRedraw) => {
                assert!(!self.redrawn, "there was a free redraw this turn");
                let animal = self.three_alike().expect("three animals in Basecamp are the same");
                self.redrawn = true;
                self.redraw((0..4).filter(|&i| self.animals[i as usize] == Some(animal)).collect());
            }
            (Phase::Pick, Action::Redraw { places }) => {
                assert!((1..16).contains(&places), "a redraw is for 1 to 4 places");
                self.pay(me);
                self.redraw((0..4).filter(|i| places >> i & 1 == 1).collect());
            }
            (Phase::Pick, Action::Pick { tile, animal, compass }) => {
                if compass {
                    self.pay(me);
                } else {
                    assert_eq!(tile, animal, "a mixed pair costs a compass");
                }
                self.tile = self.tiles[tile as usize].take();
                self.animal = self.animals[animal as usize].take();
                self.empty_tiles = vec![tile];
                self.empty_animals = vec![animal];
                self.phase = Phase::PlaceTile;
            }
            (Phase::PlaceTile, Action::PlaceTile { space, rotation }) => {
                assert!(rotation < 6, "a tile has six sides");
                let at = self.maps[me].spaces()[space as usize];
                self.maps[me].place(at, self.tile.take().expect("there is a tile to place"), rotation);
                self.phase = Phase::PlaceAnimal;
            }
            (Phase::PlaceAnimal, Action::PlaceAnimal { tile }) => {
                let animal = self.animal.take().expect("there is an animal to place");
                assert!(self.maps[me].can_take(tile as usize, animal), "{animal:?} can't live there");
                let placed = &mut self.maps[me].tiles[tile as usize];
                placed.animal = Some(animal);
                self.compasses[me] += placed.tile.compass as u8;
                self.end_turn();
            }
            (Phase::PlaceAnimal, Action::SendBack) => {
                let animal = self.animal.take().expect("there is an animal to place");
                self.bag[animal as usize] += 1;
                self.end_turn();
            }
            (phase, action) => panic!("{action:?} isn't legal in {phase:?}"),
        }
    }

    fn pay(&mut self, seat: usize) {
        assert!(self.compasses[seat] > 0, "this costs a compass");
        self.compasses[seat] -= 1;
    }

    fn redraw(&mut self, places: Vec<u8>) {
        for &place in &places {
            self.set_aside.extend(self.animals[place as usize].take());
        }
        self.empty_animals = places;
        self.phase = Phase::Draw;
    }

    fn end_turn(&mut self) {
        self.redrawn = false;
        if self.round == ROUNDS && self.current + 1 == self.num_players() {
            self.phase = Phase::Over;
            return;
        }
        if self.tiles_left == 0 {
            self.empty_tiles.clear();
        }
        self.turn_done = true;
        self.phase = Phase::Draw;
    }

    /// What can be drawn now, and how many of each there are.
    pub fn draw_outcomes(&self) -> Vec<(Drawn, u8)> {
        if self.empty_tiles.is_empty() {
            let animals = crate::ANIMALS.into_iter().filter(|&animal| self.bag[animal as usize] > 0);
            animals.map(|animal| (Drawn::Animal(animal), self.bag[animal as usize])).collect()
        } else {
            let unseen = (0..TILES.len()).filter(|&tile| self.unseen[tile]);
            unseen.map(|tile| (Drawn::Tile(tile as u8), 1)).collect()
        }
    }

    /// This came out of the bag. Panics if it can't have.
    pub fn draw(&mut self, what: Drawn) {
        assert!(self.is_draw(), "nothing is being drawn");
        match what {
            Drawn::Tile(tile) => {
                assert!(self.unseen[tile as usize], "tile {tile} has come up already");
                self.unseen[tile as usize] = false;
                self.tiles_left -= 1;
                let place = self.empty_tiles.remove(0);
                self.tiles[place as usize] = Some(tile);
            }
            Drawn::Animal(animal) => {
                assert!(self.empty_tiles.is_empty(), "a tile comes first");
                assert!(self.bag[animal as usize] > 0, "there is no {animal:?} in the bag");
                self.bag[animal as usize] -= 1;
                let place = self.empty_animals.remove(0);
                self.animals[place as usize] = Some(animal);
            }
        }
        if !self.empty_tiles.is_empty() || !self.empty_animals.is_empty() {
            return;
        }
        for animal in self.set_aside.drain(..) {
            self.bag[animal as usize] += 1;
        }
        if self.animals.iter().all(|&animal| animal == self.animals[0]) {
            self.redraw(vec![0, 1, 2, 3]); // four alike never stay
            return;
        }
        if self.turn_done {
            self.turn_done = false;
            self.current = (self.current + 1) % self.num_players();
            self.round += (self.current == 0) as u8;
        }
        self.phase = Phase::Pick;
    }

    /// Draw something at random, and say what.
    pub fn draw_random(&mut self, rng: &mut Rng) -> Drawn {
        let outcomes = self.draw_outcomes();
        let mut n = rng.below(outcomes.iter().map(|&(_, count)| count as usize).sum());
        for (what, count) in outcomes {
            if n < count as usize {
                self.draw(what);
                return what;
            }
            n -= count as usize;
        }
        unreachable!("one of them was drawn")
    }

    /// Everyone's points, if the game ended now.
    pub fn scores(&self) -> Vec<Score> {
        scores(&self.maps, &self.cards, &self.compasses)
    }

    /// The seats from first to last place. More compasses break a tie, and then the seat that started earlier.
    pub fn ranking(&self) -> Vec<usize> {
        let scores = self.scores();
        let mut seats: Vec<usize> = (0..self.num_players()).collect();
        seats.sort_by_key(|&seat| std::cmp::Reverse((scores[seat].total(), self.compasses[seat])));
        seats
    }
}
