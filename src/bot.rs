#![allow(dead_code)]
#![allow(unused_variables)]

use std::fmt::{Debug, Display};
use std::io;
use std::ops::{Index, IndexMut};

use itertools::Itertools;

macro_rules! parse_type {
    ($x:expr, $t:ident) => {
        $x.parse::<$t>().unwrap()
    };
}

macro_rules! parse_i16 {
    ($x:expr) => {
        parse_type!($x, i16)
    };
}

macro_rules! parse_usize {
    ($x:expr) => {
        parse_type!($x, usize)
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

enum Action {
    PlaceTracks(Coord),
    AutoPlace(Coord, Coord),
    DisruptTracks(Coord),
    DisruptRegion(usize),
    Wait,
}

impl Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::PlaceTracks(coordinates) => {
                format!("PLACE_TRACKS {} {}", coordinates.x, coordinates.y)
            }
            Self::AutoPlace(from, to) => {
                format!("AUTOPLACE {} {} {} {}", from.x, from.y, to.x, to.y)
            }
            Self::DisruptTracks(coordinates) => {
                format!("DISRUPT {} {}", coordinates.x, coordinates.y)
            }
            Self::DisruptRegion(region_id) => format!("DISRUPT {region_id}"),
            Self::Wait => "WAIT".to_owned(),
        };

        write!(f, "{}", s)
    }
}

#[derive(Eq, PartialEq, Clone, Copy)]
enum PlayerType {
    Me,
    Foe,
    Neutral,
}

struct Player {
    id: i16,
    score: usize,
    player_type: PlayerType,
}

impl Player {
    fn new(id: i16, score: usize, player_type: PlayerType) -> Self {
        Player {
            id,
            score,
            player_type,
        }
    }

    fn update_score(&mut self, score: usize) {
        self.score = score;
    }
}

pub struct OutOfBoundsError;

#[derive(Clone)]
enum SquareType {
    Plains,
    River,
    Mountains,
    Poi,
    Town(Town),
    Tracks(PlayerType),
    Inked,
}

impl Display for SquareType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Plains => "🌱",
            Self::River => "🌊",
            Self::Mountains => "🌋",
            Self::Poi => "🗼",
            Self::Town(_) => "🏘️",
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

#[derive(Clone)]
struct Square {
    region_id: usize,
    square_type: SquareType,
}

impl Square {
    fn get() -> Self {
        let square_inputs = get_input_vector!();
        Self {
            region_id: parse_usize!(square_inputs[0]),
            square_type: SquareType::from(&square_inputs[1]),
        }
    }

    fn change_type(&mut self, square_type: SquareType) {
        self.square_type = square_type;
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

impl Debug for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}-{})", self.x, self.y)
    }
}

#[derive(Clone)]
struct Region {
    coords: Vec<Coord>,
    instability: i16,
}

impl Region {
    fn empty() -> Self {
        Region {
            coords: Vec::new(),
            instability: 0,
        }
    }

    fn new(coord: Coord) -> Self {
        Region {
            coords: vec![coord],
            instability: 0,
        }
    }

    fn add_coord(&mut self, coord: Coord) {
        self.coords.push(coord);
    }

    fn is_inkable(&self) -> bool {
        self.instability < 4
    }
}

struct Map2D<T>(Vec<Vec<T>>);

impl<T> Map2D<T> {
    fn new(map: Vec<Vec<T>>) -> Self {
        Map2D(map)
    }

    fn width(&self) -> usize {
        self.0[0].len()
    }

    fn height(&self) -> usize {
        self.0.len()
    }
}

impl<T> Index<Coord> for Map2D<T> {
    type Output = T;

    fn index(&self, index: Coord) -> &Self::Output {
        &self.0[index.y][index.x]
    }
}

impl<T> IndexMut<Coord> for Map2D<T> {
    fn index_mut(&mut self, index: Coord) -> &mut Self::Output {
        &mut self.0[index.y][index.x]
    }
}

impl<T> FromIterator<Vec<T>> for Map2D<T> {
    fn from_iter<I: IntoIterator<Item = Vec<T>>>(iter: I) -> Self {
        Map2D(iter.into_iter().collect())
    }
}

struct Game {
    map: Map2D<Square>,
    regions: Vec<Region>,
    active_connections: Vec<Vec<bool>>,
    enemy_tracks: Vec<Coord>,
    towns: Vec<Town>,
}

impl Game {
    fn get_new(width: i16, height: i16) -> Self {
        let mut regions: Vec<Region> = Vec::with_capacity(40);
        let map = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| {
                        let square = Square::get();
                        match regions.get_mut(square.region_id) {
                            Some(region) => region.add_coord(Coord::from_i16_unsafe(x, y)),
                            None => {
                                let mut region_extender =
                                    vec![Region::empty(); square.region_id - regions.len()];
                                region_extender.push(Region::new(Coord::from_i16_unsafe(x, y)));

                                regions.append(&mut region_extender);
                            }
                        }
                        square
                    })
                    .collect::<Vec<Square>>()
            })
            .collect::<Map2D<Square>>();

        Game {
            map,
            regions,
            active_connections: Vec::new(),
            enemy_tracks: Vec::new(),
            towns: Vec::new(),
        }
    }

    fn add_town_to_map(&mut self, town: &Town) {
        let region_id = self.map[town.coord].region_id;

        self.map[town.coord].change_type(SquareType::Town(town.clone()));

        if let Some(region) = self.regions.get_mut(region_id) {
            region.instability = 4;
        }
    }

    fn get_turn_info(&mut self, me: &Player, foe: &Player) {
        let mut active_connections = vec![vec![false; self.towns.len()]; self.towns.len()];
        let mut enemy_tracks = Vec::with_capacity(self.enemy_tracks.len());
        for y in 0..self.map.height() {
            for x in 0..self.map.width() {
                let inputs = get_input_vector!();
                let tracks_owner = parse_i16!(inputs[0]);

                let instability = parse_i16!(inputs[1]); // region inked (destroyed) when this >= 3.
                let inked = parse_i16!(inputs[2]); // true if region is destroyed.

                // if this cell is part of one or more railway connections, this will be town ids (separated by -) in a list separated by commas. e.g. 0-1,1-2,1-3. "x" otherwise.
                let part_of_active_connections_str: &str = inputs[3].trim();
                if part_of_active_connections_str != "x" {
                    let part_of_active_connections = part_of_active_connections_str
                        .split(",")
                        .map(|x| x.split("-").map(|x| parse_usize!(x)).collect_vec())
                        .collect_vec();

                    for active_connection in part_of_active_connections {
                        active_connections[active_connection[0]][active_connection[1]] = true;
                        active_connections[active_connection[1]][active_connection[0]] = true;
                    }
                }

                let coord = Coord { x, y };

                if inked == 1 {
                    self.map[coord].change_type(SquareType::Inked)
                } else if tracks_owner != -1 {
                    let owner = match tracks_owner {
                        2 => PlayerType::Neutral,
                        val if val == me.id => PlayerType::Me,
                        val if val == foe.id => PlayerType::Foe,
                        _ => panic!("Oops, I did it again! {}", tracks_owner),
                    };

                    if owner == PlayerType::Foe {
                        enemy_tracks.push(coord);
                    }

                    self.map[coord].update_tracks(owner);
                }
            }
        }
        self.active_connections = active_connections;
        self.enemy_tracks = enemy_tracks;
    }

    fn get_towns(&mut self) {
        let town_count = get_input!(i16);
        self.towns = (0..town_count)
            .map(|_| {
                let town = Town::get();
                self.add_town_to_map(&town);
                town
            })
            .collect();
    }

    fn print_map(&self) {
        for row in self.map.0.iter() {
            let mut row_s = "".to_owned();
            for square in row {
                row_s += square.to_string().as_str();
            }
            eprintln!("{}", row_s);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct TownID(usize);

#[derive(Clone)]
struct Town {
    id: TownID,
    coord: Coord,
    desired_connections: Vec<TownID>,
}

impl Town {
    fn get() -> Self {
        let inputs = get_input_vector!();

        let desired_connections_str = inputs[3].trim();

        let desired_connections = if desired_connections_str == "x" {
            vec![]
        } else {
            inputs[3]
                .trim()
                .split(",")
                .map(|x| TownID(parse_usize!(x)))
                .collect()
        };

        Self {
            id: TownID(parse_usize!(inputs[0])),
            coord: Coord::from_i16_unsafe(parse_i16!(inputs[1]), parse_i16!(inputs[2])),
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
    let mut me = Player::new(my_id, 0, PlayerType::Me);
    let mut foe = Player::new(my_id ^ 1, 0, PlayerType::Foe);

    let width = get_input!(i16);
    let height = get_input!(i16);
    let mut game = Game::get_new(width, height);
    game.get_towns();

    // game loop
    loop {
        let my_score = get_input!(usize);
        let foe_score = get_input!(usize);
        me.update_score(my_score);
        foe.update_score(foe_score);

        game.get_turn_info(&me, &foe);

        let mut best_placement = (usize::MAX, None);

        for (i, town) in game.towns.iter().enumerate() {
            for desired_connection in town.desired_connections.iter() {
                let new_town = &game.towns[desired_connection.0];

                if game.active_connections[town.id.0][new_town.id.0] {
                    continue;
                }

                let distance = town.coord.distance(&new_town.coord);

                if distance < best_placement.0 {
                    best_placement = (
                        distance,
                        Some(Action::AutoPlace(town.coord, new_town.coord)),
                    );
                }
            }
        }

        let mut best_disruption = (i16::MIN, None);

        for coordinates in game.enemy_tracks.iter() {
            let region = &game.regions[game.map[*coordinates].region_id];
            if region.is_inkable() && region.instability > best_disruption.0 {
                best_disruption = (
                    region.instability,
                    Some(Action::DisruptTracks(*coordinates)),
                )
            }
        }

        game.print_map();

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");

        // AUTOPLACE x1 y1 x2 y2 | PLACE_TRACKS x y | DISRUPT regionId | MESSAGE text
        let mut actions = vec![];

        if let Some(placement_move) = best_placement.1 {
            actions.push(placement_move);
        }

        if let Some(disruption_move) = best_disruption.1 {
            actions.push(disruption_move);
        }

        if actions.is_empty() {
            actions.push(Action::Wait);
        }

        let actions_string = actions
            .into_iter()
            .map(|action| action.to_string())
            .join(";");

        println!("{}", actions_string);
    }
}
