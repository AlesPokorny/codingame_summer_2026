#![allow(dead_code)]
#![allow(unused_variables)]

use std::fmt::Display;
use std::io;
use std::ops::{Index, IndexMut};

macro_rules! parse_type {
    ($x:expr, $t:ident) => {
        $x.parse::<$t>().unwrap()
    };
}

macro_rules! parse_number {
    ($x:expr) => {
        parse_type!($x, i16)
    };
}

macro_rules! get_input {
    ($t:ident) => {{
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();
        line.trim().parse::<$t>().unwrap()
    }};
}

macro_rules! get_input_vector {
    () => {{
        let mut input_line = String::new();
        io::stdin().read_line(&mut input_line).unwrap();
        input_line
            .split(" ")
            .map(|x| x.trim().to_owned())
            .collect::<Vec<String>>()
    }};
}

enum PlayerType {
    Me,
    Foe,
    Neutral,
}

struct Player {
    id: i16,
    score: i16,
    player_type: PlayerType,
}

impl Player {
    fn new(id: i16, score: i16, player_type: PlayerType) -> Self {
        Player {
            id,
            score,
            player_type,
        }
    }
}

pub struct OutOfBoundsError;

enum SquareType {
    Plains,
    River,
    Mountains,
    Poi,
    Town(Town),
    Tracks(PlayerType),
    Inked,
}

// TODO: figure out if we also wanna print tracks. I'd say maybe, probably not
impl Display for SquareType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Plains => "🌱",
            Self::River => "🌊",
            Self::Mountains => "⛰️",
            Self::Poi => "🗼",
            Self::Town(_) => "🏢",
            Self::Inked => "⬛",
            Self::Tracks(player_type) => match player_type {
                PlayerType::Foe => "⚔️",
                PlayerType::Me => "🤖",
                PlayerType::Neutral => "🇨🇭",
            },
        }
        .to_owned();
        write!(f, "{}", c)
    }
}

impl From<&String> for SquareType {
    fn from(s: &String) -> Self {
        match s.as_str() {
            "0" => SquareType::Plains,
            "1" => SquareType::River,
            "2" => SquareType::Mountains,
            "3" => SquareType::Poi,
            _ => panic!("Invalid input, got {}", s),
        }
    }
}

struct Square {
    region_id: i16,
    square_type: SquareType,
}

impl Square {
    fn get() -> Self {
        let square_inputs = get_input_vector!();
        Self {
            region_id: parse_number!(square_inputs[0]),
            square_type: SquareType::from(&square_inputs[1]),
        }
    }

    fn change_kind(&mut self, kind: SquareType) {
        self.square_type = kind;
    }

    fn update_tracks(&mut self, owner: PlayerType) {
        self.square_type = SquareType::Tracks(owner);
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.square_type)
    }
}

#[derive(Clone, Copy)]
struct Coord {
    x: usize,
    y: usize,
}

impl Coord {
    fn from_i16(x: i16, y: i16, max_x: i16, max_y: i16) -> Result<Self, OutOfBoundsError> {
        if (0..max_x).contains(&x) & (0..max_y).contains(&y) {
            return Ok(Self {
                x: x as usize,
                y: y as usize,
            });
        }
        Err(OutOfBoundsError)
    }

    fn from_i16_unsafe(x: i16, y: i16) -> Self {
        Self {
            x: x as usize,
            y: y as usize,
        }
    }

    fn distance(&self, other: &Coord) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.x, self.y)
    }
}

struct Map2D {
    map: Vec<Vec<Square>>,
}

impl Map2D {
    fn get_new(width: i16, height: i16) -> Self {
        let map = (0..height)
            .map(|_| (0..width).map(|_| Square::get()).collect::<Vec<Square>>())
            .collect::<Vec<Vec<Square>>>();
        Map2D { map }
    }

    fn add_town_to_map(&mut self, town: &Town) {
        let square = &mut self[town.coord];
        square.square_type = SquareType::Town(town.clone());
    }

    fn print(&self) {
        for row in self.map.iter() {
            let mut row_s = "".to_owned();
            for square in row {
                row_s += square.to_string().as_str();
            }
            eprintln!("{}", row_s);
        }
    }
}

impl Index<Coord> for Map2D {
    type Output = Square;

    fn index(&self, index: Coord) -> &Self::Output {
        &self.map[index.y][index.x]
    }
}

impl IndexMut<Coord> for Map2D {
    fn index_mut(&mut self, index: Coord) -> &mut Self::Output {
        &mut self.map[index.y][index.x]
    }
}

#[derive(Clone, Copy, PartialEq)]
struct TownID(i16);

#[derive(Clone)]
struct Town {
    id: TownID,
    coord: Coord,
    desired_connections: Vec<TownID>,
}

impl Town {
    fn get() -> Self {
        let inputs = get_input_vector!();
        let desired_connections = if inputs[3].len() > 1 {
            inputs[3]
                .trim()
                .split(",")
                .map(|x| TownID(parse_number!(x)))
                .collect()
        } else {
            vec![]
        };

        Self {
            id: TownID(parse_number!(inputs[0])),
            coord: Coord::from_i16_unsafe(parse_number!(inputs[1]), parse_number!(inputs[2])),
            desired_connections,
        }
    }
}

impl PartialEq for Town {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/**
 * Connect towns with your train tracks and disrupt the opponent's.
 **/
pub fn main() {
    let my_id = get_input!(i16);
    let me = Player::new(my_id, 0, PlayerType::Me);
    let foe = Player::new(my_id ^ 1, 0, PlayerType::Foe);

    let width = get_input!(i16);
    let height = get_input!(i16);
    let mut map = Map2D::get_new(width, height);

    let town_count = get_input!(i16);
    let towns: Vec<Town> = (0..town_count)
        .map(|_| {
            let town = Town::get();
            map.add_town_to_map(&town);
            town
        })
        .collect();

    // game loop
    loop {
        let my_score = get_input!(i16);
        let foe_score = get_input!(i16);
        for y in 0..height as usize {
            for x in 0..width as usize {
                let inputs = get_input_vector!();
                let tracks_owner = parse_number!(inputs[0]);

                // TODO: This assumes that tracks can't disappear. Not sure if that is true
                if tracks_owner != -1 {
                    let owner = match tracks_owner {
                        2 => PlayerType::Neutral,
                        val if val == me.id => PlayerType::Me,
                        val if val == foe.id => PlayerType::Foe,
                        _ => panic!("Oops, I did it again! {}", tracks_owner),
                    };
                    let coord = Coord { x, y };
                    map[coord].update_tracks(owner);
                }

                // not for this league
                let instability = parse_number!(inputs[1]); // region inked (destroyed) when this >= 3.
                let inked = parse_number!(inputs[2]); // true if region is destroyed.

                let part_of_active_connections = inputs[3].trim().to_string(); // if this cell is part of one or more railway connections, this will be town ids (separated by -) in a list separated by commas. e.g. 0-1,1-2,1-3. "x" otherwise.
            }
        }

        let mut closest_pair = (usize::MAX, None, None);

        for (i, town) in towns.iter().enumerate() {
            for desired_connection in town.desired_connections.iter() {
                let new_town = &towns[desired_connection.0 as usize];

                let distance = town.coord.distance(&new_town.coord);

                if distance < closest_pair.0 {
                    closest_pair = (distance, Some(town), Some(new_town));
                }
            }
        }

        map.print();

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");

        // AUTOPLACE x1 y1 x2 | PLACE_TRACKS x y | DISRUPT regionId | MESSAGE text
        let town_a = closest_pair.1.unwrap();
        let town_b = closest_pair.2.unwrap();
        println!("AUTOPLACE {} {}", town_a.coord, town_b.coord);
    }
}
