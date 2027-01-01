//! What a map is worth.
//!
//! Inside, a set of tiles is a number with a bit for each: bit 3 is `map.tiles[3]`.

use crate::{ANIMALS, Animal, HABITATS, Habitat, Hex, Map};
use std::collections::BTreeMap;

/// How one kind of animal scores. `RULES.md` says what each card does. The same letter is another rule for another animal,
/// but for Family and Intermediate, which are for all five together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Card {
    A,
    B,
    C,
    D,
    Family,
    Intermediate,
    E,
    F,
    G,
    H,
    /// Only for the Bear and the Hawk.
    I,
}

impl Card {
    /// The cards that are for one animal.
    pub fn of(animal: Animal) -> &'static [Card] {
        use Card::*;
        const ALL: [Card; 9] = [A, B, C, D, E, F, G, H, I];
        if matches!(animal, Animal::Bear | Animal::Hawk) { &ALL } else { &ALL[..8] }
    }
    /// The card with this number on the site.
    pub fn from_number(number: u64) -> Option<Card> {
        use Card::*;
        [A, B, C, D, Family, Intermediate, E, F, G, H, I].get(number as usize).copied()
    }
}

/// A player's points.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Score {
    /// For the Bear, Elk, Salmon, Hawk and Fox.
    pub animals: [u16; 5],
    /// The size of the largest area of each habitat: Mountain, Forest, Prairie, Wetland, River.
    pub habitats: [u16; 5],
    /// For having a larger one than others.
    pub bonus: [u16; 5],
    pub compasses: u16,
}

impl Score {
    pub fn total(&self) -> u16 {
        let sum = |points: &[u16; 5]| points.iter().sum::<u16>();
        sum(&self.animals) + sum(&self.habitats) + sum(&self.bonus) + self.compasses
    }
}

/// Everyone's points.
pub fn scores(maps: &[Map], cards: &[Card; 5], compasses: &[u8]) -> Vec<Score> {
    let largest: Vec<[u16; 5]> = maps.iter().map(largest_habitats).collect();
    let score = |seat: usize| Score {
        animals: animal_points(&maps[seat], cards),
        habitats: largest[seat],
        bonus: std::array::from_fn(|habitat| {
            let others = (0..maps.len()).filter(|&other| other != seat).map(|other| largest[other][habitat]);
            bonus(largest[seat][habitat], &others.collect::<Vec<_>>())
        }),
        compasses: compasses[seat] as u16,
    };
    (0..maps.len()).map(score).collect()
}

/// The points for the largest area of a habitat. Two players: 2 for the larger one, 1 each when equal. More players: 3 for
/// the largest and 1 for the second, 2 each when two share the first place, 1 each when more do.
fn bonus(mine: u16, others: &[u16]) -> u16 {
    if mine == 0 {
        return 0;
    }
    let larger = others.iter().filter(|&&other| other > mine).count();
    let equal = others.iter().filter(|&&other| other == mine).count();
    match (others.len(), larger, equal) {
        (1, 0, 0) => 2,
        (1, 0, 1) => 1,
        (1, ..) => 0,
        (_, 0, 0) => 3,
        (_, 0, 1) => 2,
        (_, 0, _) => 1,
        (_, 1, 0) => 1,
        _ => 0,
    }
}

/// The size of the largest area of each habitat: tiles whose touching sides both show it.
pub fn largest_habitats(map: &Map) -> [u16; 5] {
    let near = neighbours(map);
    HABITATS.map(|habitat| {
        let joins = |i: usize, d: usize| {
            near[i][d].filter(|&j| map.tiles[i].side(d) == habitat && map.tiles[j].side((d + 3) % 6) == habitat)
        };
        let linked: Vec<u32> = (0..map.tiles.len()).map(|i| (0..6).filter_map(|d| joins(i, d)).fold(0, with)).collect();
        let tiles = tiles_where(map, |i| map.tiles[i].has(habitat));
        groups(tiles, &linked).iter().map(|group| group.count_ones() as u16).max().unwrap_or(0)
    })
}

/// The points for the Bears, Elk, Salmon, Hawks and Foxes on a map.
pub fn animal_points(map: &Map, cards: &[Card; 5]) -> [u16; 5] {
    let look = Look::new(map);
    ANIMALS.map(|animal| look.points(animal, cards[animal as usize]))
}

/// The value at `n`, or the last one.
fn step(points: &[u16], n: usize) -> u16 {
    points[n.min(points.len() - 1)]
}

fn with(set: u32, tile: usize) -> u32 {
    set | 1 << tile
}

fn members(set: u32) -> impl Iterator<Item = usize> + Clone {
    (0..32).filter(move |&i| set >> i & 1 == 1)
}

fn tiles_where(map: &Map, test: impl Fn(usize) -> bool) -> u32 {
    (0..map.tiles.len()).filter(|&i| test(i)).fold(0, with)
}

/// For each tile, the tile in each direction.
fn neighbours(map: &Map) -> Vec<[Option<usize>; 6]> {
    map.tiles.iter().map(|tile| std::array::from_fn(|d| map.find(tile.at.next(d)))).collect()
}

/// The connected groups in a set of tiles.
fn groups(tiles: u32, linked: &[u32]) -> Vec<u32> {
    let (mut left, mut groups) = (tiles, Vec::new());
    while left != 0 {
        let mut group = left & left.wrapping_neg();
        loop {
            let more = group | members(group).fold(0, |set, i| set | linked[i]) & tiles;
            if more == group {
                break;
            }
            group = more;
        }
        left &= !group;
        groups.push(group);
    }
    groups
}

/// The most points that shapes without a common tile can have together. Each shape is a set of tiles and its points.
fn best_split(tiles: u32, shapes: &[(u32, u16)]) -> u16 {
    fn best(tiles: u32, shapes: &[(u32, u16)], known: &mut BTreeMap<u32, u16>) -> u16 {
        if tiles == 0 {
            return 0;
        }
        if let Some(&points) = known.get(&tiles) {
            return points;
        }
        // Either no shape has the first tile, or one of these has.
        let first = tiles & tiles.wrapping_neg();
        let mut most = best(tiles & !first, shapes, known);
        for &(shape, points) in shapes {
            if shape & first != 0 && shape & !tiles == 0 {
                most = most.max(points + best(tiles & !shape, shapes, known));
            }
        }
        known.insert(tiles, most);
        most
    }
    if shapes.is_empty() { 0 } else { best(tiles, shapes, &mut BTreeMap::new()) }
}

/// A map, with everything the cards ask about it.
struct Look<'a> {
    map: &'a Map,
    near: Vec<[Option<usize>; 6]>,
    /// The tiles next to each tile.
    around: Vec<u32>,
    /// Where each animal is.
    at: [u32; 5],
}

impl Look<'_> {
    fn new(map: &Map) -> Look<'_> {
        let near = neighbours(map);
        let around = near.iter().map(|near| near.iter().flatten().fold(0, |set, &i| with(set, i))).collect();
        let at = ANIMALS.map(|animal| tiles_where(map, |i| map.tiles[i].animal == Some(animal)));
        Look { map, near, around, at }
    }

    fn points(&self, animal: Animal, card: Card) -> u16 {
        let sizes = || self.groups(animal).into_iter().map(|group| group.count_ones() as usize);
        match (card, animal) {
            (Card::Family, _) => sizes().map(|n| step(&[0, 2, 5, 9], n)).sum(),
            (Card::Intermediate, _) => sizes().map(|n| step(&[0, 0, 5, 8, 12], n)).sum(),
            (_, Animal::Bear) => self.bears(card),
            (_, Animal::Elk) => self.elk(card),
            (_, Animal::Salmon) => self.salmon(card),
            (_, Animal::Hawk) => self.hawks(card),
            (_, Animal::Fox) => self.foxes(card),
        }
    }

    fn animals(&self) -> u32 {
        self.at.iter().fold(0, |all, set| all | set)
    }
    fn groups(&self, animal: Animal) -> Vec<u32> {
        groups(self.at[animal as usize], &self.around)
    }
    /// The tiles that touch a set of tiles and aren't in it.
    fn touching(&self, tiles: u32) -> u32 {
        members(tiles).fold(0, |set, i| set | self.around[i]) & !tiles
    }
    /// How many kinds of animals are in a set of tiles.
    fn kinds(&self, tiles: u32) -> usize {
        self.at.iter().filter(|&&at| at & tiles != 0).count()
    }
    fn has(&self, habitat: Habitat) -> u32 {
        tiles_where(self.map, |i| self.map.tiles[i].has(habitat))
    }

    fn bears(&self, card: Card) -> u16 {
        let groups = self.groups(Animal::Bear);
        let of_size = |n: u32| groups.iter().copied().filter(move |group| group.count_ones() == n);
        let count = |n: u32| of_size(n).count() as u16;
        match card {
            // Pairs.
            Card::A => step(&[0, 4, 11, 19, 27], of_size(2).count()),
            // Groups of three.
            Card::B => 10 * count(3),
            // One, two and three, and more for having all of them.
            Card::C => {
                let all = (1..=3).all(|n| count(n) > 0);
                2 * count(1) + 5 * count(2) + 8 * count(3) + if all { 3 } else { 0 }
            }
            // Two, three and four.
            Card::D => 5 * count(2) + 8 * count(3) + 13 * count(4),
            // Lone bears next to an empty space.
            Card::E => {
                3 * of_size(1).filter(|&bear| self.around[bear.trailing_zeros() as usize].count_ones() < 6).count()
                    as u16
            }
            // Groups of three or more that touch all the other animals.
            Card::F => {
                let full = |&&group: &&u32| group.count_ones() >= 3 && self.kinds(self.touching(group)) == 4;
                12 * groups.iter().filter(full).count() as u16
            }
            // Pairs with a Forest under at least one of the two.
            Card::G => {
                let forest = self.has(Habitat::Forest);
                step(&[0, 5, 12, 20, 29], of_size(2).filter(|pair| pair & forest != 0).count())
            }
            // Only the size that gives the most.
            Card::H => (3 * count(1)).max(6 * count(2)).max(10 * count(3)).max(14 * count(4)),
            // Lone bears that touch a salmon.
            _ => {
                let salmon = self.at[Animal::Salmon as usize];
                step(
                    &[0, 3, 6, 9, 13, 17, 22, 27],
                    of_size(1).filter(|&bear| self.touching(bear) & salmon != 0).count(),
                )
            }
        }
    }

    fn elk(&self, card: Card) -> u16 {
        let groups = self.groups(Animal::Elk);
        let split = |shapes: &dyn Fn(u32) -> Vec<(u32, u16)>| -> u16 {
            groups.iter().map(|&herd| best_split(herd, &shapes(herd))).sum()
        };
        match card {
            // Straight lines.
            Card::A => split(&|herd| {
                let mut lines = Vec::new();
                for elk in members(herd) {
                    for direction in 0..3 {
                        let (mut line, mut last) = (1 << elk, elk);
                        for points in [2, 5, 9, 13] {
                            lines.push((line, points));
                            match self.near[last][direction].filter(|&next| herd >> next & 1 == 1) {
                                Some(next) => (line, last) = (with(line, next), next),
                                None => break,
                            }
                        }
                    }
                }
                lines
            }),
            // One elk, a pair, a triangle or a diamond.
            Card::B => split(&|herd| self.close_shapes(herd, [2, 5, 9, 13])),
            // Any herd.
            Card::C => {
                groups.iter().map(|herd| step(&[0, 2, 4, 7, 10, 14, 18, 23, 28], herd.count_ones() as usize)).sum()
            }
            // Rings around a space, or a part of one.
            Card::D => split(&|herd| {
                let mut arcs: Vec<(u32, u16)> = members(herd).map(|elk| (1 << elk, 2)).collect();
                let mut centres: Vec<Hex> = Vec::new();
                for elk in members(herd) {
                    centres.extend((0..6).map(|d| self.map.tiles[elk].at.next(d)));
                }
                centres.sort_by_key(|at| (at.q, at.r));
                centres.dedup();
                for centre in centres {
                    let ring: [u32; 6] =
                        std::array::from_fn(|d| self.map.find(centre.next(d)).map_or(0, |i| 1 << i & herd));
                    for start in 0..6 {
                        let mut arc = ring[start];
                        for (length, points) in [(2, 5), (3, 8), (4, 12), (5, 16), (6, 21)] {
                            arc |= ring[(start + length - 1) % 6];
                            if arc.count_ones() as usize != length {
                                break;
                            }
                            arcs.push((arc, points));
                        }
                    }
                }
                arcs
            }),
            // Three in a gentle bend.
            Card::E => step(
                &[0, 10, 21, 33],
                split(&|herd| {
                    let mut bends = Vec::new();
                    for middle in members(herd) {
                        for d in 0..6 {
                            if let (Some(a), Some(b)) = (self.near[middle][d], self.near[middle][(d + 2) % 6]) {
                                let bend = with(with(1 << middle, a), b);
                                if bend & !herd == 0 {
                                    bends.push((bend, 1));
                                }
                            }
                        }
                    }
                    bends
                }) as usize,
            ),
            // Triangles, with fewer points for the animals that touch them.
            Card::F => split(&|herd| {
                let triangles = self.close_shapes(herd, [0, 0, 1, 0]).into_iter().filter(|&(_, points)| points > 0);
                let animals = self.animals();
                triangles.map(|(shape, _)| (shape, 13 - (self.touching(shape) & animals).count_ones() as u16)).collect()
            }),
            // As B, with a Prairie under at least one of the shape.
            Card::G => {
                let prairie = self.has(Habitat::Prairie);
                split(&|herd| {
                    let mut shapes = self.close_shapes(herd, [3, 6, 10, 14]);
                    shapes.retain(|(shape, _)| shape & prairie != 0);
                    shapes
                })
            }
            // Pairs that lie in the same direction.
            _ => {
                let mut counts = vec![[0; 3]];
                for &herd in &groups {
                    let more = self.pairs_by_direction(herd, &mut BTreeMap::new());
                    counts =
                        counts.iter().flat_map(|a| more.iter().map(|b| std::array::from_fn(|i| a[i] + b[i]))).collect();
                    counts.sort();
                    counts.dedup();
                }
                let points = |pairs: &[usize; 3]| pairs.iter().map(|&n| step(&[0, 5, 12, 20, 29], n)).sum();
                counts.iter().map(points).max().unwrap_or(0)
            }
        }
    }

    /// Every elk, pair, triangle and diamond (two triangles with a common side) in a herd, with these points.
    fn close_shapes(&self, herd: u32, points: [u16; 4]) -> Vec<(u32, u16)> {
        let mut shapes = Vec::new();
        let mut triangles: Vec<u32> = Vec::new();
        for a in members(herd) {
            shapes.push((1 << a, points[0]));
            for b in members(self.around[a] & herd).filter(|&b| b > a) {
                shapes.push((1 << a | 1 << b, points[1]));
                let third = self.around[a] & self.around[b] & herd;
                triangles.extend(members(third).filter(|&c| c > b).map(|c| 1 << a | 1 << b | 1 << c));
            }
        }
        for (i, &one) in triangles.iter().enumerate() {
            shapes.push((one, points[2]));
            let others = triangles[i + 1..].iter().filter(|&other| (one | other).count_ones() == 4);
            shapes.extend(others.map(|other| (one | other, points[3])));
        }
        shapes
    }

    /// The ways to pair up a herd: how many pairs lie in each of the three directions.
    fn pairs_by_direction(&self, herd: u32, known: &mut BTreeMap<u32, Vec<[usize; 3]>>) -> Vec<[usize; 3]> {
        if herd.count_ones() < 2 {
            return vec![[0; 3]];
        }
        if let Some(ways) = known.get(&herd) {
            return ways.clone();
        }
        let first = herd.trailing_zeros() as usize;
        let rest = herd & !(1 << first);
        let mut ways = self.pairs_by_direction(rest, known);
        for d in 0..6 {
            if let Some(other) = self.near[first][d].filter(|&other| rest >> other & 1 == 1) {
                for mut way in self.pairs_by_direction(rest & !(1 << other), known) {
                    way[d % 3] += 1;
                    ways.push(way);
                }
            }
        }
        ways.sort();
        ways.dedup();
        known.insert(herd, ways.clone());
        ways
    }

    fn salmon(&self, card: Card) -> u16 {
        // A run is a group in which no salmon touches more than two others.
        let in_line = |run: &u32| members(*run).all(|i| (self.around[i] & run).count_ones() <= 2);
        let runs = self.groups(Animal::Salmon).into_iter().filter(in_line);
        let animals = self.animals();
        let bears = self.at[Animal::Bear as usize];
        let river = self.has(Habitat::River);
        runs.map(|run| {
            let length = run.count_ones() as usize;
            match card {
                Card::A => step(&[0, 2, 5, 8, 12, 16, 20, 25], length),
                Card::B => step(&[0, 2, 4, 9, 11, 17], length),
                Card::C => step(&[0, 0, 0, 10, 12, 15], length),
                // One for each salmon and each animal that touches the run.
                Card::D => length as u16 + (self.touching(run) & animals).count_ones() as u16,
                Card::E if self.is_zigzag(run) => step(&[0, 2, 5, 9, 13, 17, 21], length),
                Card::E => 0,
                // One more for each bear that touches the run.
                Card::F => {
                    step(&[0, 1, 3, 7, 10, 13, 17, 22], length) + (self.touching(run) & bears).count_ones() as u16
                }
                // One more for each salmon on a River.
                Card::G => step(&[0, 2, 4, 7, 10, 14], length) + (run & river).count_ones() as u16,
                // Runs of three or more score for every group of other animals, by how many of it touch the run.
                _ if length < 3 => 0,
                _ => {
                    let others = [Animal::Bear, Animal::Elk, Animal::Hawk, Animal::Fox];
                    let groups = others.into_iter().flat_map(|animal| self.groups(animal));
                    groups.map(|group| step(&[0, 1, 3, 5], (self.touching(run) & group).count_ones() as usize)).sum()
                }
            }
        })
        .sum()
    }

    /// Whether a run turns left and right in turn, by one sixth each time. Two salmon always do.
    fn is_zigzag(&self, run: u32) -> bool {
        if run.count_ones() <= 2 {
            return true;
        }
        let Some(end) = members(run).find(|&i| (self.around[i] & run).count_ones() == 1) else {
            return false; // a closed ring
        };
        let (mut left, mut last, mut directions) = (run & !(1 << end), end, Vec::new());
        while left != 0 {
            let next = (0..6).find_map(|d| self.near[last][d].filter(|&i| left >> i & 1 == 1).map(|i| (d, i)));
            let (direction, i) = next.expect("a run is connected");
            directions.push(direction);
            (left, last) = (left & !(1 << i), i);
        }
        let turn = (directions[1] + 6 - directions[0]) % 6;
        (turn == 1 || turn == 5) && directions.windows(3).all(|three| three[0] == three[2])
    }

    fn hawks(&self, card: Card) -> u16 {
        let hawks = self.at[Animal::Hawk as usize];
        let alone = |&hawk: &usize| self.around[hawk] & hawks == 0;
        // Two hawks see each other along a straight line with at least one space and no hawk between them.
        let mut pairs = Vec::new();
        for a in members(hawks) {
            for b in members(hawks).filter(|&b| b > a) {
                if let Some(between) = self.between(a, b).filter(|between| between & hawks == 0) {
                    pairs.push((1 << a | 1 << b, between));
                }
            }
        }
        // How many hawks see one of these animals, past anything but a hawk.
        let see = |hawk: usize, animal: Animal| {
            let target = self.at[animal as usize];
            members(target).filter(move |&i| self.between(hawk, i).is_some_and(|between| between & hawks == 0))
        };
        match card {
            Card::A => step(&[0, 2, 5, 8, 11, 14, 18, 22, 26], members(hawks).filter(alone).count()),
            // Lone hawks that see another hawk.
            Card::B => {
                let seen = pairs.iter().fold(0, |set, (pair, _)| set | pair);
                step(&[0, 0, 5, 9, 12, 16, 20, 24, 28], members(seen).filter(alone).count())
            }
            // Every line of sight.
            Card::C => 3 * pairs.len() as u16,
            // Pairs of hawks that see each other, by the kinds of animals between them. Each hawk is in one pair.
            Card::D => {
                let shapes = pairs.iter().map(|&(pair, between)| (pair, step(&[0, 4, 7, 9], self.kinds(between))));
                best_split(hawks, &shapes.collect::<Vec<_>>())
            }
            // Pairs of hawks that see each other and no third one.
            Card::E => {
                let sees = |hawk: usize| pairs.iter().filter(|(pair, _)| pair >> hawk & 1 == 1).count();
                7 * pairs.iter().filter(|&&(pair, _)| members(pair).all(|hawk| sees(hawk) == 1)).count() as u16
            }
            // Hawks that see a fox, but not past a fox right beside them.
            Card::F => {
                let foxes = self.at[Animal::Fox as usize];
                let watches = |&hawk: &usize| {
                    see(hawk, Animal::Fox).any(|fox| {
                        let d = self.map.tiles[hawk].at.towards(self.map.tiles[fox].at).expect("they are in line");
                        self.near[hawk][d].is_none_or(|next| foxes >> next & 1 == 0)
                    })
                };
                step(&[0, 2, 5, 8, 10, 16, 18, 25], members(hawks).filter(watches).count())
            }
            // Pairs of hawks that see each other over three or more habitats. Each hawk is in one pair.
            Card::G => {
                let habitats = |tiles: u32| HABITATS.iter().filter(|&&habitat| self.has(habitat) & tiles != 0).count();
                let wide = pairs.iter().filter(|(_, between)| habitats(*between) >= 3).map(|&(pair, _)| (pair, 1));
                step(&[0, 7, 14, 22, 30], best_split(hawks, &wide.collect::<Vec<_>>()) as usize)
            }
            // Empty spaces that touch a hawk.
            Card::H => {
                let mut empty: Vec<Hex> = Vec::new();
                for hawk in members(hawks) {
                    let sides = (0..6).filter(|&d| self.near[hawk][d].is_none());
                    empty.extend(sides.map(|d| self.map.tiles[hawk].at.next(d)));
                }
                empty.sort_by_key(|at| (at.q, at.r));
                empty.dedup();
                match empty.len() {
                    0..=2 => 0,
                    3..=5 => 2,
                    6..=8 => 4,
                    9..=11 => 7,
                    12..=15 => 10,
                    16..=19 => 14,
                    20..=24 => 18,
                    25..=29 => 22,
                    _ => 27,
                }
            }
            // Hawks that see an elk and a fox.
            _ => {
                let both =
                    |&hawk: &usize| see(hawk, Animal::Elk).next().is_some() && see(hawk, Animal::Fox).next().is_some();
                step(&[0, 3, 6, 9, 13, 17, 22, 27], members(hawks).filter(both).count())
            }
        }
    }

    /// The tiles between two others, if they are in a straight line and at least one space apart.
    fn between(&self, a: usize, b: usize) -> Option<u32> {
        let (from, to) = (self.map.tiles[a].at, self.map.tiles[b].at);
        let direction = from.towards(to).filter(|_| from.distance(to) >= 2)?;
        let spaces = std::iter::successors(Some(from.next(direction)), |at| Some(at.next(direction)));
        Some(spaces.take_while(|&at| at != to).filter_map(|at| self.map.find(at)).fold(0, with))
    }

    fn foxes(&self, card: Card) -> u16 {
        let foxes = self.at[Animal::Fox as usize];
        // How many of each other animal are in a set of tiles.
        let others = |tiles: u32| [0, 1, 2, 3].map(|animal: usize| (self.at[animal] & tiles).count_ones() as usize);
        let many = |tiles: u32| others(tiles).iter().filter(|&&n| n >= 2).count();
        if card == Card::D {
            // Pairs of foxes that touch, by how many animals lie twice or more around them. Each fox is in one pair.
            let mut pairs = Vec::new();
            for a in members(foxes) {
                for b in members(self.around[a] & foxes).filter(|&b| b > a) {
                    let pair = 1 << a | 1 << b;
                    pairs.push((pair, step(&[0, 5, 7, 9, 11], many(self.touching(pair)))));
                }
            }
            return best_split(foxes, &pairs);
        }
        let one = |fox: usize| {
            let around = self.around[fox];
            match card {
                // Each kind of animal around it, foxes too.
                Card::A => self.kinds(around) as u16,
                // Each animal that is there twice or more.
                Card::B => step(&[0, 3, 5, 7], many(around)),
                // How many of the most common one.
                Card::C => others(around).into_iter().max().unwrap_or(0) as u16,
                // Four or more animals around it.
                Card::E => step(&[0, 0, 0, 0, 2, 2, 4], (around & self.animals()).count_ones() as usize),
                // Exactly two kinds.
                Card::F => {
                    if self.kinds(around) == 2 {
                        3
                    } else {
                        0
                    }
                }
                // Each habitat on the sides that touch it.
                Card::G => {
                    let sides = (0..6).filter_map(|d| self.near[fox][d].map(|i| self.map.tiles[i].side((d + 3) % 6)));
                    sides.fold(0_u32, |set, habitat| set | 1 << habitat as u32).count_ones() as u16
                }
                // For an animal that is there once, one twice and one three times.
                _ => (1..=3).filter(|n| others(around).contains(n)).map(|n| [0, 1, 2, 2][n]).sum(),
            }
        };
        members(foxes).map(one).sum()
    }
}
