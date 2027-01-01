//! Wilds' rules, as the interface and the tools use them. The rules themselves are in `wilds/`.

use crate::game::{Game, Setup, Waiting, number, numbers, players_of, setup, some_of, yes};
use serde_json::{Value, json};
use wilds::{ANIMALS, Animal, BASIC_STARTERS, BASIC_TILES, Card, Deal, Drawn, HABITATS, Phase, STARTERS, TILES};
pub use wilds::{Action, Rng, State, Table};

impl crate::game::Table for Table {
    fn players(&self) -> usize {
        self.players
    }
    /// 3 players with the Expanded bag (`b` without) are `3e`.
    fn code(&self) -> String {
        format!("{}{}", self.players, if self.expanded_bag { 'e' } else { 'b' })
    }
    fn read(code: &str) -> Option<Table> {
        let [players, bag] = code.chars().collect::<Vec<_>>().try_into().ok()?;
        Some(Table {
            players: players.to_digit(10).filter(|n| (2..=4).contains(n))? as usize,
            expanded_bag: matches!(bag, 'e' | 'b').then_some(bag == 'e')?,
        })
    }
}

fn card_number(card: Card) -> u64 {
    (0..).find(|&n| Card::from_number(n) == Some(card)).expect("every card has a number")
}

impl Game for State {
    const ID: &str = "wilds";
    const SUPPORTS: &str = r#"{"players":[2,3,4],"expandedBag":[false,true]}"#;
    type Table = Table;
    type Action = Action;

    fn tables(supports: &Value) -> Result<Vec<Table>, String> {
        let sizes = players_of(supports, &[2, 3, 4])?;
        let bags = some_of(supports, "expandedBag", &[false, true], Value::as_bool)?;
        let table = |players, expanded_bag| Table { players, expanded_bag };
        Ok(sizes.iter().flat_map(|&players| bags.iter().map(move |&bag| table(players, bag))).collect())
    }
    fn number(action: Action) -> u32 {
        action.number()
    }

    fn start(setup: &Setup, _seat: usize) -> Result<State, String> {
        let table = Table { players: number(setup, "players")? as usize, expanded_bag: yes(setup, "expandedBag")? };
        let (all_starters, all_tiles) =
            if table.expanded_bag { (STARTERS.len(), TILES.len()) } else { (BASIC_STARTERS, BASIC_TILES) };
        let four = |key: &str, below: usize| -> Result<[u8; 4], String> {
            let list = numbers::<u8>(setup, key)?.try_into().map_err(|_| format!("\"{key}\" isn't four numbers"))?;
            let fine = |list: &[u8; 4]| list.iter().all(|&n| (n as usize) < below);
            Some(list).filter(fine).ok_or(format!("\"{key}\" has a number that is too high"))
        };
        let cards = numbers::<u64>(setup, "cards")?.into_iter().map(Card::from_number).collect::<Option<Vec<_>>>();
        let starters = numbers::<u8>(setup, "starters")?;
        if !(2..=4).contains(&table.players)
            || starters.len() != table.players
            || starters.iter().any(|&starter| starter as usize >= all_starters)
        {
            return Err("\"starters\" and \"players\" don't fit".into());
        }
        Ok(State::new(&Deal {
            table,
            cards: cards.and_then(|cards| cards.try_into().ok()).ok_or("\"cards\" isn't five cards")?,
            starters,
            tiles: four("firstTiles", all_tiles)?,
            animals: four("firstAnimals", 5)?.map(|n| ANIMALS[n as usize]),
        }))
    }
    fn waiting(&self) -> Waiting {
        match self.phase {
            Phase::Over => Waiting::Over,
            Phase::Draw => Waiting::Chance,
            _ => Waiting::For(self.current),
        }
    }
    fn legal_numbers(&self) -> Vec<u32> {
        self.legal_actions().into_iter().map(Action::number).collect()
    }
    fn act(&mut self, action: u32) -> Result<(), String> {
        let found = self.legal_actions().into_iter().find(|legal| legal.number() == action);
        self.apply(found.ok_or(format!("{action} isn't legal"))?);
        Ok(())
    }
    fn drawn(&mut self, what: u32) -> Result<(), String> {
        let can = self.draw_outcomes().into_iter().find(|&(drawn, _)| drawn_number(drawn) == what);
        self.draw(can.ok_or(format!("{what} can't come out of the bag"))?.0);
        Ok(())
    }

    fn deal(table: Table, rng: &mut Rng) -> Setup {
        let deal = Deal::random(table, rng);
        setup(json!({
            "players": table.players,
            "expandedBag": table.expanded_bag,
            "cards": deal.cards.map(card_number),
            "starters": deal.starters,
            "firstTiles": deal.tiles,
            "firstAnimals": deal.animals.map(|animal| animal as u8),
        }))
    }
    fn draw_any(&mut self, rng: &mut Rng) -> u32 {
        drawn_number(self.draw_random(rng))
    }
    fn places(&self) -> Vec<usize> {
        self.ranking()
    }
    fn seen_by(&self, _seat: usize) -> Value {
        let number = |animal: Option<Animal>| animal.map(|animal| animal as u8);
        let maps = self.maps.iter().map(|map| {
            let tiles = map.tiles.iter().map(|t| json!([t.at.q, t.at.r, t.number, t.rotation, number(t.animal)]));
            tiles.collect::<Vec<Value>>()
        });
        let scores = self.scores().into_iter().map(|s| json!([s.animals, s.habitats, s.bonus, s.compasses, s.total()]));
        json!({
            "round": self.round,
            "cards": self.cards.map(card_number),
            "basecamp": [self.tiles.map(|tile| json!(tile)), self.animals.map(|animal| json!(number(animal)))],
            "bag": self.bag,
            "tilesLeft": self.tiles_left,
            "compasses": self.compasses,
            "redrawn": self.redrawn,
            "taken": [json!(self.tile), json!(number(self.animal))],
            "maps": maps.collect::<Vec<_>>(),
            "scores": scores.collect::<Vec<_>>(),
        })
    }

    fn chapter(&self) -> Option<String> {
        Some(format!("Turn {} of 20", self.round))
    }
    fn describe(&self, name: &dyn Fn(usize) -> String) -> String {
        let places = (0..4).map(|i| {
            let tile = self.tiles[i].map_or("no tile".into(), |tile| tile_text(tile as usize));
            format!(
                "  {i}: {tile}, and {}\n",
                self.animals[i].map_or("no animal".into(), |animal| format!("{animal:?}"))
            )
        });
        let mut text = format!("  Basecamp:\n{}", places.collect::<String>());
        for (seat, score) in self.scores().into_iter().enumerate() {
            text += &format!("  Seat {seat} ({}): {} points: ", name(seat), score.total());
            let animals = ANIMALS.iter().map(|&animal| format!("{animal:?} {}", score.animals[animal as usize]));
            let habitats = HABITATS.iter().map(|&habitat| {
                let (size, bonus) = (score.habitats[habitat as usize], score.bonus[habitat as usize]);
                if bonus > 0 { format!("{habitat:?} {size}+{bonus}") } else { format!("{habitat:?} {size}") }
            });
            text += &animals.chain(habitats).collect::<Vec<_>>().join(", ");
            text += &format!(", compasses {}\n", score.compasses);
        }
        text
    }
    fn action_text(&self, action: u32) -> String {
        let map = &self.maps[self.current];
        match Action::from_number(action) {
            Some(Action::FreeRedraw) => "free redraw".into(),
            Some(Action::Redraw { places }) => {
                let places: Vec<String> = (0..4).filter(|i| places >> i & 1 == 1).map(|i| i.to_string()).collect();
                format!("pay a compass to redraw {}", places.join(", "))
            }
            Some(Action::Pick { tile, animal, compass }) => {
                let what = self.animals[animal as usize].map_or("nothing".into(), |animal| format!("{animal:?}"));
                format!("take tile {tile} and {what} {animal}{}", if compass { " for a compass" } else { "" })
            }
            Some(Action::PlaceTile { space, rotation }) => {
                let at = map.spaces()[space as usize];
                format!("tile to ({}, {}) turned {rotation}", at.q, at.r)
            }
            Some(Action::PlaceAnimal { tile }) => {
                let at = map.tiles[tile as usize].at;
                format!("animal to ({}, {})", at.q, at.r)
            }
            Some(Action::SendBack) => "send the animal back".into(),
            None => format!("no such action: {action}"),
        }
    }
    fn draw_text(&self, what: u32, _name: &dyn Fn(usize) -> String) -> String {
        match self.draw_outcomes().first() {
            Some((Drawn::Tile(_), _)) => format!("New in Basecamp: {}", tile_text(what as usize)),
            _ => format!("New in Basecamp: {:?}", ANIMALS[what as usize]),
        }
    }
}

fn drawn_number(what: Drawn) -> u32 {
    match what {
        Drawn::Tile(tile) => tile as u32,
        Drawn::Animal(animal) => animal as u32,
    }
}

fn tile_text(number: usize) -> String {
    let tile = TILES[number];
    let habitats: Vec<String> =
        HABITATS.iter().filter(|habitat| tile.sides.contains(habitat)).map(|habitat| format!("{habitat:?}")).collect();
    let animals: Vec<String> =
        ANIMALS.iter().filter(|&&animal| tile.takes(animal)).map(|animal| format!("{animal:?}")).collect();
    let compass = if tile.compass { ", compass" } else { "" };
    format!("tile {number} ({} for {}{compass})", habitats.join("-"), animals.join("/"))
}
