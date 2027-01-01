//! The tiles and the animals.

/// What a side of a tile shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Habitat {
    Mountain,
    Forest,
    Prairie,
    Wetland,
    River,
}

pub const HABITATS: [Habitat; 5] =
    [Habitat::Mountain, Habitat::Forest, Habitat::Prairie, Habitat::Wetland, Habitat::River];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Animal {
    Bear,
    Elk,
    Salmon,
    Hawk,
    Fox,
}

pub const ANIMALS: [Animal; 5] = [Animal::Bear, Animal::Elk, Animal::Salmon, Animal::Hawk, Animal::Fox];

/// What is printed on a tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tile {
    /// The habitat on each side, in the order of [`crate::DIRECTIONS`], when the tile isn't turned.
    pub sides: [Habitat; 6],
    /// The animals that can live on it: bit 0 is the Bear, bit 4 the Fox.
    pub animals: u8,
    /// Whether placing an animal here earns a compass.
    pub compass: bool,
}

impl Tile {
    /// Whether this animal can live here.
    pub const fn takes(&self, animal: Animal) -> bool {
        self.animals >> animal as u8 & 1 == 1
    }
}

/// A row of the lists below: the six sides (Mountain, Forest, Prairie, Wetland, River by their first letters), the animals
/// (Bear, Elk, Salmon, Hawk, Fox), and whether it has a compass.
const fn tile(letters: &[u8; 6], animals: &[u8], compass: bool) -> Tile {
    let mut sides = [Habitat::Mountain; 6];
    let mut i = 0;
    while i < 6 {
        sides[i] = match letters[i] {
            b'M' => Habitat::Mountain,
            b'F' => Habitat::Forest,
            b'P' => Habitat::Prairie,
            b'W' => Habitat::Wetland,
            b'R' => Habitat::River,
            _ => panic!("no such habitat"),
        };
        i += 1;
    }
    let mut mask = 0;
    let mut i = 0;
    while i < animals.len() {
        mask |= 1
            << match animals[i] {
                b'B' => Animal::Bear,
                b'E' => Animal::Elk,
                b'S' => Animal::Salmon,
                b'H' => Animal::Hawk,
                b'F' => Animal::Fox,
                _ => panic!("no such animal"),
            } as u8;
        i += 1;
    }
    Tile { sides, animals: mask, compass }
}

/// How many of [`TILES`] are in the game without the Expanded bag.
pub const BASIC_TILES: usize = 85;
/// How many of [`STARTERS`] are in the game without the Expanded bag.
pub const BASIC_STARTERS: usize = 5;

/// Every tile. Its place in this list is its number. Those from 85 on come with the Expanded bag.
#[rustfmt::skip]
pub const TILES: [Tile; 130] = [
    tile(b"MMMMMM", b"B", true), // 0
    tile(b"MMMMMM", b"E", true), // 1
    tile(b"MMMMMM", b"E", true), // 2
    tile(b"MMMMMM", b"H", true), // 3
    tile(b"MMMMMM", b"H", true), // 4
    tile(b"FFFFFF", b"B", true), // 5
    tile(b"FFFFFF", b"B", true), // 6
    tile(b"FFFFFF", b"E", true), // 7
    tile(b"FFFFFF", b"F", true), // 8
    tile(b"FFFFFF", b"F", true), // 9
    tile(b"PPPPPP", b"E", true), // 10
    tile(b"PPPPPP", b"E", true), // 11
    tile(b"PPPPPP", b"S", true), // 12
    tile(b"PPPPPP", b"S", true), // 13
    tile(b"PPPPPP", b"F", true), // 14
    tile(b"WWWWWW", b"S", true), // 15
    tile(b"WWWWWW", b"S", true), // 16
    tile(b"WWWWWW", b"H", true), // 17
    tile(b"WWWWWW", b"F", true), // 18
    tile(b"WWWWWW", b"F", true), // 19
    tile(b"RRRRRR", b"B", true), // 20
    tile(b"RRRRRR", b"B", true), // 21
    tile(b"RRRRRR", b"S", true), // 22
    tile(b"RRRRRR", b"H", true), // 23
    tile(b"RRRRRR", b"H", true), // 24
    tile(b"MMMFFF", b"BE", false), // 25
    tile(b"MMMFFF", b"SF", false), // 26
    tile(b"MMMFFF", b"HF", false), // 27
    tile(b"MMMFFF", b"BS", false), // 28
    tile(b"MMMFFF", b"BEH", false), // 29
    tile(b"MMMFFF", b"SHF", false), // 30
    tile(b"MMMPPP", b"BH", false), // 31
    tile(b"MMMPPP", b"ES", false), // 32
    tile(b"MMMPPP", b"EF", false), // 33
    tile(b"MMMPPP", b"BF", false), // 34
    tile(b"MMMPPP", b"BES", false), // 35
    tile(b"MMMPPP", b"BHF", false), // 36
    tile(b"MMMWWW", b"SH", false), // 37
    tile(b"MMMWWW", b"EH", false), // 38
    tile(b"MMMWWW", b"BE", false), // 39
    tile(b"MMMWWW", b"HF", false), // 40
    tile(b"MMMWWW", b"BSF", false), // 41
    tile(b"MMMWWW", b"ESH", false), // 42
    tile(b"MMMRRR", b"ES", false), // 43
    tile(b"MMMRRR", b"BS", false), // 44
    tile(b"MMMRRR", b"BH", false), // 45
    tile(b"MMMRRR", b"SF", false), // 46
    tile(b"MMMRRR", b"EF", false), // 47
    tile(b"MMMRRR", b"BEF", false), // 48
    tile(b"FFFPPP", b"BE", false), // 49
    tile(b"FFFPPP", b"SH", false), // 50
    tile(b"FFFPPP", b"HF", false), // 51
    tile(b"FFFPPP", b"EH", false), // 52
    tile(b"FFFPPP", b"BF", false), // 53
    tile(b"FFFPPP", b"BSH", false), // 54
    tile(b"FFFWWW", b"ES", false), // 55
    tile(b"FFFWWW", b"BH", false), // 56
    tile(b"FFFWWW", b"BS", false), // 57
    tile(b"FFFWWW", b"SF", false), // 58
    tile(b"FFFWWW", b"BF", false), // 59
    tile(b"FFFWWW", b"EHF", false), // 60
    tile(b"FFFRRR", b"EF", false), // 61
    tile(b"FFFRRR", b"SH", false), // 62
    tile(b"FFFRRR", b"BE", false), // 63
    tile(b"FFFRRR", b"HF", false), // 64
    tile(b"FFFRRR", b"BS", false), // 65
    tile(b"FFFRRR", b"ESF", false), // 66
    tile(b"PPPWWW", b"BH", false), // 67
    tile(b"PPPWWW", b"EF", false), // 68
    tile(b"PPPWWW", b"SF", false), // 69
    tile(b"PPPWWW", b"EH", false), // 70
    tile(b"PPPWWW", b"BEF", false), // 71
    tile(b"PPPWWW", b"SHF", false), // 72
    tile(b"PPPRRR", b"BF", false), // 73
    tile(b"PPPRRR", b"SH", false), // 74
    tile(b"PPPRRR", b"ES", false), // 75
    tile(b"PPPRRR", b"EH", false), // 76
    tile(b"PPPRRR", b"BES", false), // 77
    tile(b"PPPRRR", b"BHF", false), // 78
    tile(b"WWWRRR", b"BE", false), // 79
    tile(b"WWWRRR", b"ES", false), // 80
    tile(b"WWWRRR", b"BH", false), // 81
    tile(b"WWWRRR", b"SF", false), // 82
    tile(b"WWWRRR", b"HF", false), // 83
    tile(b"WWWRRR", b"ESH", false), // 84
    tile(b"MMMMMM", b"B", true), // 85
    tile(b"FFFFFF", b"E", true), // 86
    tile(b"PPPPPP", b"F", true), // 87
    tile(b"WWWWWW", b"H", true), // 88
    tile(b"RRRRRR", b"S", true), // 89
    tile(b"RRMMFF", b"B", true), // 90
    tile(b"MMRRFF", b"B", true), // 91
    tile(b"PPMMFF", b"E", true), // 92
    tile(b"MMPPFF", b"E", true), // 93
    tile(b"WWMMRR", b"H", true), // 94
    tile(b"MMWWRR", b"H", true), // 95
    tile(b"PPFFWW", b"F", true), // 96
    tile(b"FFPPWW", b"F", true), // 97
    tile(b"PPWWRR", b"S", true), // 98
    tile(b"WWPPRR", b"S", true), // 99
    tile(b"MMMMMM", b"BEH", false), // 100
    tile(b"FFFFFF", b"BEF", false), // 101
    tile(b"PPPPPP", b"ESF", false), // 102
    tile(b"WWWWWW", b"SHF", false), // 103
    tile(b"RRRRRR", b"BSH", false), // 104
    tile(b"WWMMFF", b"BES", false), // 105
    tile(b"PPMMRR", b"BHF", false), // 106
    tile(b"WWMMPP", b"BSF", false), // 107
    tile(b"PPFFRR", b"ESH", false), // 108
    tile(b"WWFFRR", b"EHF", false), // 109
    tile(b"MMMMFF", b"BE", false), // 110
    tile(b"FFFFMM", b"HF", false), // 111
    tile(b"MMMMPP", b"BS", false), // 112
    tile(b"PPPPMM", b"SH", false), // 113
    tile(b"MMMMWW", b"BF", false), // 114
    tile(b"WWWWMM", b"ES", false), // 115
    tile(b"MMMMRR", b"EF", false), // 116
    tile(b"RRRRMM", b"BH", false), // 117
    tile(b"FFFFPP", b"HF", false), // 118
    tile(b"PPPPFF", b"BE", false), // 119
    tile(b"FFFFWW", b"BH", false), // 120
    tile(b"WWWWFF", b"EF", false), // 121
    tile(b"FFFFRR", b"ES", false), // 122
    tile(b"RRRRFF", b"EH", false), // 123
    tile(b"PPPPWW", b"EH", false), // 124
    tile(b"WWWWPP", b"SF", false), // 125
    tile(b"PPPPRR", b"BS", false), // 126
    tile(b"RRRRPP", b"SH", false), // 127
    tile(b"WWWWRR", b"BF", false), // 128
    tile(b"RRRRWW", b"SF", false), // 129
];

/// The three tiles a player starts with: the top one, and the two below it from left to right. The last five come with the
/// Expanded bag.
#[rustfmt::skip]
pub const STARTERS: [[Tile; 3]; 10] = [
    [tile(b"MMMMMM", b"B", true), tile(b"FFFWWW", b"EHF", false), tile(b"PPPRRR", b"BS", false)],
    [tile(b"WWWWWW", b"H", true), tile(b"FFFRRR", b"ESH", false), tile(b"MMMPPP", b"BF", false)],
    [tile(b"PPPPPP", b"F", true), tile(b"WWWRRR", b"SHF", false), tile(b"MMMFFF", b"BE", false)],
    [tile(b"FFFFFF", b"E", true), tile(b"MMMRRR", b"BEH", false), tile(b"PPPWWW", b"SF", false)],
    [tile(b"RRRRRR", b"S", true), tile(b"FFFPPP", b"BES", false), tile(b"MMMWWW", b"HF", false)],
    [tile(b"RRRRRR", b"B", true), tile(b"MMMWWW", b"BHF", false), tile(b"PPPFFF", b"ES", false)],
    [tile(b"WWWWWW", b"S", true), tile(b"MMMPPP", b"BSF", false), tile(b"RRRFFF", b"EH", false)],
    [tile(b"MMMMMM", b"H", true), tile(b"PPPRRR", b"BHF", false), tile(b"WWWFFF", b"ES", false)],
    [tile(b"PPPPPP", b"E", true), tile(b"MMMFFF", b"BEH", false), tile(b"RRRWWW", b"SF", false)],
    [tile(b"FFFFFF", b"F", true), tile(b"PPPWWW", b"SHF", false), tile(b"MMMRRR", b"BE", false)],
];
