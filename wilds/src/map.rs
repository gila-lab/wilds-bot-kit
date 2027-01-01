//! A player's map: hexagonal tiles, and the animals on them.

use crate::{Animal, Habitat, STARTERS, TILES, Tile};

/// A space on a map. The first tile is at (0, 0); `q` counts to the east, `r` to the south-east.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hex {
    pub q: i8,
    pub r: i8,
}

/// The six neighbours of a space: east, north-east, north-west, west, south-west, south-east.
pub const DIRECTIONS: [(i8, i8); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

impl Hex {
    pub fn next(self, direction: usize) -> Hex {
        let (q, r) = DIRECTIONS[direction];
        Hex { q: self.q + q, r: self.r + r }
    }
    pub fn distance(self, other: Hex) -> usize {
        let (q, r) = (self.q as i32 - other.q as i32, self.r as i32 - other.r as i32);
        (q.abs().max(r.abs()).max((q + r).abs())) as usize
    }
    /// The direction to a space in a straight line from here.
    pub fn towards(self, other: Hex) -> Option<usize> {
        let distance = self.distance(other) as i8;
        DIRECTIONS
            .iter()
            .position(|&(q, r)| distance > 0 && other.q - self.q == q * distance && other.r - self.r == r * distance)
    }
}

/// A tile on a map.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placed {
    pub at: Hex,
    /// Its number in [`TILES`]. The starting tiles have 200 and up.
    pub number: u8,
    /// How many sixths it was turned clockwise.
    pub rotation: u8,
    pub tile: Tile,
    pub animal: Option<Animal>,
}

impl Placed {
    /// What it shows in a direction.
    pub fn side(&self, direction: usize) -> Habitat {
        self.tile.sides[(direction + self.rotation as usize) % 6]
    }
    pub fn has(&self, habitat: Habitat) -> bool {
        self.tile.sides.contains(&habitat)
    }
}

/// A player's map. It never has more than 23 tiles.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Map {
    /// In the order in which they were placed.
    pub tiles: Vec<Placed>,
}

impl Map {
    /// The map at the start, with one of the [`STARTERS`].
    pub fn new(starter: usize) -> Map {
        let places = [(Hex { q: 0, r: 0 }, 0), (Hex { q: -1, r: 1 }, 5), (Hex { q: 0, r: 1 }, 0)];
        let mut tiles = Vec::with_capacity(23);
        for (i, (at, rotation)) in places.into_iter().enumerate() {
            let number = (200 + 3 * starter + i) as u8;
            tiles.push(Placed { at, number, rotation, tile: STARTERS[starter][i], animal: None });
        }
        Map { tiles }
    }

    /// Which of `tiles` is at a space.
    pub fn find(&self, at: Hex) -> Option<usize> {
        self.tiles.iter().position(|tile| tile.at == at)
    }

    /// The empty spaces next to a tile, where the next one can go. An action says which by its place in this list.
    pub fn spaces(&self) -> Vec<Hex> {
        let mut spaces = Vec::with_capacity(32);
        for tile in &self.tiles {
            for direction in 0..6 {
                let space = tile.at.next(direction);
                if !spaces.contains(&space) && self.find(space).is_none() {
                    spaces.push(space);
                }
            }
        }
        spaces.sort_by_key(|space| (space.r, space.q));
        spaces
    }

    pub fn place(&mut self, at: Hex, number: u8, rotation: u8) {
        self.tiles.push(Placed { at, number, rotation, tile: TILES[number as usize], animal: None });
    }

    /// Whether this animal can go on this tile.
    pub fn can_take(&self, tile: usize, animal: Animal) -> bool {
        self.tiles.get(tile).is_some_and(|placed| placed.animal.is_none() && placed.tile.takes(animal))
    }
}
