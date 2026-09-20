#![allow(dead_code)]

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fmt::{Debug, Display};
use std::io;
use std::ops::{Index, IndexMut};
use std::time::Instant;

use rand::prelude::*;

use itertools::Itertools;

const DIRECTIONS: [(i16, i16); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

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

pub enum Action {
    PlaceTracks(Coord),
    AutoPlace(Coord, Coord),
    DisruptTracks(Coord),
    DisruptRegion(usize),
    Wait,
}

impl Action {
    pub fn placements_from_coordinate_vec(coordinates: Vec<Coord>) -> Vec<Self> {
        coordinates.into_iter().map(Self::PlaceTracks).collect_vec()
    }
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
pub enum PlayerType {
    Me,
    Foe,
    Neutral,
}

impl PlayerType {
    pub fn as_points(&self) -> i16 {
        match self {
            Self::Foe => -1,
            Self::Neutral => 0,
            Self::Me => 1,
        }
    }
}

pub struct Player {
    id: i16,
    score: usize,
    player_type: PlayerType,
}

impl Player {
    pub fn new(id: i16, score: usize, player_type: PlayerType) -> Self {
        Player {
            id,
            score,
            player_type,
        }
    }

    pub fn update_score(&mut self, score: usize) {
        self.score = score;
    }
}

pub struct OutOfBoundsError;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum SquareType {
    Plains,
    River,
    Mountains,
    Poi,
    Town(TownID),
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

#[derive(Clone, Copy)]
pub struct Square {
    pub region_id: usize,
    pub square_type: SquareType,
}

impl Square {
    pub fn get() -> Self {
        let square_inputs = get_input_vector!();
        Self {
            region_id: parse_usize!(square_inputs[0]),
            square_type: SquareType::from(&square_inputs[1]),
        }
    }

    pub fn change_type(&mut self, square_type: SquareType) {
        self.square_type = square_type;
    }

    pub fn update_tracks(&mut self, owner: PlayerType) {
        self.square_type = SquareType::Tracks(owner);
    }

    pub fn track_cost(&self) -> u16 {
        match self.square_type {
            SquareType::Tracks(_) | SquareType::Town(_) => 0,
            SquareType::Plains => 1,
            SquareType::River => 2,
            SquareType::Mountains => 3,
            SquareType::Poi => 3,
            _ => u16::MAX,
        }
    }

    pub fn is_buildable(&self) -> bool {
        matches!(
            self.square_type,
            SquareType::Plains | SquareType::River | SquareType::Mountains | SquareType::Poi
        )
    }

    pub fn is_buildable_or_reusable(&self) -> bool {
        matches!(
            self.square_type,
            SquareType::Plains
                | SquareType::River
                | SquareType::Mountains
                | SquareType::Poi
                | SquareType::Tracks(_)
        )
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.square_type)
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Coord {
    pub x: usize,
    pub y: usize,
}

impl Coord {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn from_numeric<T>(x: T, y: T, max_x: T, max_y: T) -> Result<Self, OutOfBoundsError>
    where
        T: PartialOrd + TryInto<usize> + From<u8>,
    {
        if (T::from(0)..max_x).contains(&x)
            && (T::from(0)..max_y).contains(&y)
            && let (Ok(x_usize), Ok(y_usize)) = (x.try_into(), y.try_into())
        {
            return Ok(Self {
                x: x_usize,
                y: y_usize,
            });
        }
        Err(OutOfBoundsError)
    }

    pub fn from_i16_unsafe(x: i16, y: i16) -> Self {
        Self {
            x: x as usize,
            y: y as usize,
        }
    }

    pub fn distance(&self, other: &Coord) -> usize {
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
pub struct Region {
    coords: Vec<Coord>,
    instability: i16,
}

impl Region {
    pub fn empty() -> Self {
        Region {
            coords: Vec::new(),
            instability: 0,
        }
    }

    pub fn new(coord: Coord) -> Self {
        Region {
            coords: vec![coord],
            instability: 0,
        }
    }

    pub fn add_coord(&mut self, coord: Coord) {
        self.coords.push(coord);
    }

    pub fn is_inkable(&self) -> bool {
        self.instability < 4
    }
}

#[derive(Clone)]
pub struct Map2D<T> {
    pub map: [[T; 30]; 20],
    pub width: usize,
    pub height: usize,
}

impl<T> Map2D<T> {
    pub fn new(map: [[T; 30]; 20], width: usize, height: usize) -> Self {
        Map2D { map, width, height }
    }
    pub fn get_neighboring_coordinates(&self, coordinate: Coord) -> Vec<Coord> {
        let mut result: Vec<Coord> = Vec::with_capacity(4);

        let x = coordinate.x as i16;
        let y = coordinate.y as i16;

        for (dy, dx) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let new_x = x + dx;
            let new_y = y + dy;

            if let Ok(neighboring_coord) =
                Coord::from_numeric(new_x, new_y, self.width as i16, self.height as i16)
            {
                result.push(neighboring_coord);
            }
        }
        result
    }

    pub fn get_neighboring_coordinates_and_values(&self, coordinate: Coord) -> Vec<(Coord, &T)> {
        self.get_neighboring_coordinates(coordinate)
            .into_iter()
            .map(|coord| (coord, &self[coord]))
            .collect()
    }
}

impl<T> Index<Coord> for Map2D<T> {
    type Output = T;

    fn index(&self, index: Coord) -> &Self::Output {
        &self.map[index.y][index.x]
    }
}

impl<T> Index<&Coord> for Map2D<T> {
    type Output = T;
    fn index(&self, index: &Coord) -> &Self::Output {
        &self.map[index.y][index.x]
    }
}

impl<T> IndexMut<Coord> for Map2D<T> {
    fn index_mut(&mut self, index: Coord) -> &mut Self::Output {
        &mut self.map[index.y][index.x]
    }
}

impl<T> IndexMut<&Coord> for Map2D<T> {
    fn index_mut(&mut self, index: &Coord) -> &mut Self::Output {
        &mut self.map[index.y][index.x]
    }
}

#[derive(Clone)]
pub struct Path {
    ink_cost: u16,
    path: Vec<Coord>,
}

impl Path {
    pub fn new(ink_cost: u16, path: Vec<Coord>) -> Self {
        Self { ink_cost, path }
    }

    pub fn is_active(
        &self,
        from: &TownID,
        to: &TownID,
        active_connections: &[Vec<Option<i16>>],
    ) -> bool {
        active_connections[from.0][to.0].is_none()
    }

    pub fn active_points(
        &self,
        from: &TownID,
        to: &TownID,
        active_connections: &[Vec<Option<i16>>],
    ) -> Option<i16> {
        active_connections[from.0][to.0]
    }

    pub fn to_chromosome(&self, map: &Map2D<Square>) -> Option<TrackArray> {
        let mut chromosome = [self.path[0]; CHROMOSOME_SIZE];
        let buildable_coords = self
            .path
            .iter()
            .filter(|coord| map[*coord].is_buildable())
            .collect_vec();

        if buildable_coords.is_empty() {
            return None;
        }

        for i in 0..CHROMOSOME_SIZE {
            // Gotta skip the towns...
            chromosome[i] = *buildable_coords[i % buildable_coords.len()];
        }

        Some(chromosome)
    }
}

pub struct Game {
    pub turn: usize,
    pub map: Map2D<Square>,
    pub regions: Vec<Region>,
    pub active_connections: Vec<Vec<Option<i16>>>,
    pub enemy_tracks: Vec<Coord>,
    pub towns: Vec<Town>,
    pub desired_connections: Vec<(TownID, TownID)>,
    pub shortest_paths: Vec<Vec<Option<Path>>>,
    pub is_part_of_not_active_shortest_path: Map2D<bool>,
    pub current_best_population: Vec<(TrackArray, isize)>,
}

impl Game {
    pub fn get_new(width: i16, height: i16) -> Self {
        let mut regions: Vec<Region> = Vec::with_capacity(40);
        let mut map = [[Square {
            square_type: SquareType::Inked,
            region_id: 0,
        }; 30]; 20];

        #[allow(clippy::needless_range_loop)]
        for y in 0..height as usize {
            for x in 0..width as usize {
                let square = Square::get();
                match regions.get_mut(square.region_id) {
                    Some(region) => region.add_coord(Coord { x, y }),
                    None => {
                        let mut region_extender =
                            vec![Region::empty(); square.region_id - regions.len()];
                        region_extender.push(Region::new(Coord { x, y }));

                        regions.append(&mut region_extender);
                    }
                }
                map[y][x] = square;
            }
        }

        Game {
            turn: 0,
            map: Map2D::new(map, width as usize, height as usize),
            regions,
            active_connections: Vec::new(),
            enemy_tracks: Vec::new(),
            towns: Vec::new(),
            desired_connections: Vec::new(),
            shortest_paths: Vec::new(),
            is_part_of_not_active_shortest_path: Map2D::new(
                [[false; 30]; 20],
                width as usize,
                height as usize,
            ),
            current_best_population: Vec::new(),
        }
    }

    pub fn add_town_to_map(&mut self, town: &Town) {
        let region_id = self.map[town.coord].region_id;

        self.map[town.coord].change_type(SquareType::Town(town.id));

        if let Some(region) = self.regions.get_mut(region_id) {
            region.instability = 4;
        }
    }

    pub fn get_turn_info(&mut self, me: &Player, foe: &Player) {
        self.turn += 1;

        let mut active_connections = vec![vec![None; self.towns.len()]; self.towns.len()];
        let mut enemy_tracks = Vec::with_capacity(self.enemy_tracks.len());

        let mut dummy_coord = Coord { x: 0, y: 0 };

        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let inputs = get_input_vector!();
                let tracks_owner = parse_i16!(inputs[0]);

                let instability = parse_i16!(inputs[1]); // region inked (destroyed) when this >= 3.
                let inked = parse_i16!(inputs[2]); // true if region is destroyed.

                let coord = Coord { x, y };

                let coord_region = self.map[coord].region_id;

                if self.regions[coord_region].is_inkable() {
                    self.regions[coord_region].instability = instability;
                }

                if inked == 1 {
                    self.map[coord].change_type(SquareType::Inked);
                    continue;
                } else {
                    dummy_coord = coord;
                }

                if tracks_owner == -1 {
                    continue;
                }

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

                let points_for_owner = owner.as_points();

                // if this cell is part of one or more railway connections, this will be town ids (separated by -) in a list separated by commas. e.g. 0-1,1-2,1-3. "x" otherwise.
                let part_of_active_connections_str: &str = inputs[3].trim();
                if part_of_active_connections_str != "x" {
                    let part_of_active_connections = part_of_active_connections_str
                        .split(",")
                        .map(|x| x.split("-").map(|x| parse_usize!(x)).collect_vec())
                        .collect_vec();

                    for active_connection in part_of_active_connections {
                        let conn: &mut Option<i16> =
                            &mut active_connections[active_connection[0]][active_connection[1]];
                        *conn = match conn {
                            Some(points) => Some(*points + points_for_owner),
                            None => Some(points_for_owner),
                        };

                        let conn: &mut Option<i16> =
                            &mut active_connections[active_connection[1]][active_connection[0]];
                        *conn = match conn {
                            Some(points) => Some(*points + points_for_owner),
                            None => Some(points_for_owner),
                        };
                    }
                }
            }
        }
        self.active_connections = active_connections;
        self.enemy_tracks = enemy_tracks;

        let mut updated_population = vec![];

        for (chromosome, score) in &self.current_best_population {
            let mut chromosome_modified = *chromosome;
            let mut is_valid = true;

            for (i, coord) in chromosome.iter().enumerate() {
                match self.map[coord].square_type {
                    SquareType::Inked | SquareType::Tracks(PlayerType::Foe) => {
                        is_valid = false;
                        break;
                    }
                    SquareType::Tracks(PlayerType::Me)
                    | SquareType::Tracks(PlayerType::Neutral) => {
                        chromosome_modified[i] = dummy_coord;
                    }
                    SquareType::Plains
                    | SquareType::River
                    | SquareType::Mountains
                    | SquareType::Poi => {}
                    SquareType::Town(_) => panic!("Town should not be in chromosome"),
                }
            }

            if !is_valid {
                continue;
            }

            updated_population.push((chromosome_modified, *score));
        }

        self.current_best_population = updated_population;
    }

    pub fn get_towns(&mut self) {
        let town_count = get_input!(usize);
        self.towns = (0..town_count)
            .map(|_| {
                let town = Town::get();
                self.add_town_to_map(&town);
                let mut desired_connections = town
                    .desired_connections_iter()
                    .map(|to_id| (town.id, to_id))
                    .collect_vec();
                self.desired_connections.append(&mut desired_connections);
                town
            })
            .collect();

        self.shortest_paths = vec![vec![None; town_count]; town_count]
    }

    pub fn find_shortest_paths_between_all_towns(&mut self) {
        let a_star = AStar::new(&self.map);
        let mut is_part_of_not_active_shortest_path =
            Map2D::new([[false; 30]; 20], self.map.width, self.map.height);

        for (from, to) in self.desired_connections.iter() {
            if let Some(path) = a_star.do_it(self.towns[from.0].coord, self.towns[to.0].coord) {
                if self.active_connections[from.0][to.0].is_none() {
                    for coordinate in path.path.iter() {
                        is_part_of_not_active_shortest_path[coordinate] = true;
                    }
                }
                self.shortest_paths[from.0][to.0] = Some(path);
            }
        }

        self.is_part_of_not_active_shortest_path = is_part_of_not_active_shortest_path;
    }

    pub fn calculate_track_placement_actions(&mut self, _start_time: &Instant) -> Vec<Action> {
        let mut all_buildable_coords = vec![];

        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let coord = Coord::new(x, y);

                if !self.map[coord].is_buildable() {
                    continue;
                }

                all_buildable_coords.push(coord);
            }
        }

        let mut close_to_best: Map2D<bool> =
            Map2D::new([[false; 30]; 20], self.map.width, self.map.height);
        for from_paths in self.shortest_paths.iter() {
            for path in from_paths.iter().flatten() {
                for coord in path.path.iter() {
                    let x = coord.x as i16;
                    let y = coord.y as i16;

                    #[rustfmt::skip]
                    let deltas = [
                        (0, 0),
                        (1, 0), (0, 1), (-1, 0), (0, -1),
                        (2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, -1), (1, -1), (-1, 1),
                    ];

                    for (dx, dy) in deltas.iter() {
                        let new_x = x + dx;
                        let new_y = y + dy;

                        if let Ok(close_coord) = Coord::from_numeric(
                            new_x,
                            new_y,
                            self.map.width as i16,
                            self.map.height as i16,
                        ) {
                            close_to_best[close_coord] = true;
                        }
                    }
                }
            }
        }

        let useful_coordinates = all_buildable_coords
            .iter()
            .filter(|coord| close_to_best[*coord])
            .cloned()
            .collect_vec();

        if useful_coordinates.is_empty() {
            return vec![];
        }

        let mut starter_population = self
            .current_best_population
            .iter()
            .sorted_by_key(|(_, fitness)| -*fitness)
            .take(POPULATION_SIZE / 2)
            .map(|(chromosome, _)| *chromosome)
            .collect_vec();

        for from_paths in self.shortest_paths.iter() {
            for path in from_paths.iter().flatten() {
                if let Some(new_chromosome) = path.to_chromosome(&self.map) {
                    starter_population.push(new_chromosome);
                }
            }
        }

        let (best, best_population) =
            get_best_tracks_genetic_algorithm(&useful_coordinates, self, starter_population);
        self.current_best_population = best_population;

        let mut ink_budget = 3;
        let (placement_coordinates, n_coordinates) =
            self.calculate_placement_squares_from_path(&best.0, &mut ink_budget);

        Action::placements_from_coordinate_vec(placement_coordinates[..n_coordinates].to_vec())
    }

    pub fn calculate_paths_between_towns(&self) -> Vec<Path> {
        let mut paths: Vec<Path> = Vec::new();

        let a_star = AStar::new(&self.map);

        for town in self.towns.iter() {
            for desired_connection in town.desired_connections_iter() {
                let new_town = &self.towns[desired_connection.0];

                let connection = self.active_connections[town.id.0][new_town.id.0];

                #[allow(clippy::collapsible_if)]
                if connection.is_none() || connection.unwrap().is_negative() {
                    if let Some(path) = a_star.do_it(town.coord, new_town.coord) {
                        paths.push(path)
                    }
                }
            }
        }
        paths
    }

    pub fn calculate_placement_squares_from_path(
        &self,
        path: &[Coord],
        ink_budget: &mut i16,
    ) -> ([Coord; 3], usize) {
        let mut coordinates = [Coord::new(0, 0); 3];
        let mut n = 0;

        for coordinate in path.iter() {
            if coordinates[..n].contains(coordinate) {
                continue;
            }

            let square = &self.map[coordinate];
            match square.square_type {
                SquareType::Tracks(_) | SquareType::Town(_) => continue,
                SquareType::Inked => {
                    panic!("Can't place on destroyed square. How did we get here?")
                }
                _ => {}
            }

            let track_cost = square.track_cost() as i16;

            if track_cost <= *ink_budget {
                coordinates[n] = *coordinate;
                n += 1;

                *ink_budget -= track_cost;

                if *ink_budget < 0 {
                    break;
                }
            }
        }

        (coordinates, n)
    }

    pub fn calculate_best_disruption(&self, start_time: &Instant) -> Option<Action> {
        let mut best_ranking = (isize::MAX, i16::MAX, i16::MAX);
        let mut best_region_id = None;

        let mut map_copy = self.map.clone(); // This is the only time we're going to clone this!

        for (region_id, region) in self.regions.iter().enumerate() {
            if !region.is_inkable() {
                continue;
            }

            let n_enemy_tracks = region
                .coords
                .iter()
                .filter(|coord| {
                    matches!(
                        self.map[*coord].square_type,
                        SquareType::Tracks(PlayerType::Foe)
                    )
                })
                .collect_vec()
                .len() as i16;

            if start_time.elapsed().as_millis() > 46 {
                break;
            }

            if n_enemy_tracks == 0 {
                continue;
            }

            let mut original_squares = Vec::with_capacity(3 * TURN_COUNT);

            for coord in region.coords.iter() {
                original_squares.push((*coord, map_copy[*coord]));
                map_copy[*coord].square_type = SquareType::Inked;
            }

            let score = calculate_expected_score(&map_copy, &self.towns, None);

            for (coord, original_square) in original_squares.iter().rev() {
                // In case we have repeats
                map_copy[*coord] = *original_square;
            }

            let total_score = score.1 as isize - score.0 as isize;

            let new_ranking = if score.1 > 0 {
                (total_score, -region.instability, -n_enemy_tracks)
            } else {
                (total_score, -n_enemy_tracks, -region.instability)
            };

            if new_ranking < best_ranking {
                best_ranking = new_ranking;
                best_region_id = Some(region_id);
            }
        }

        if let Some(id) = best_region_id {
            return Some(Action::DisruptRegion(id));
        }

        // If there is nothing inkable, the game should have ended
        None
    }

    pub fn print_map(&self) {
        for row in self.map.map.iter() {
            let mut row_s = "".to_owned();
            for square in row {
                row_s += square.to_string().as_str();
            }
            eprintln!("{}", row_s);
        }
    }

    pub fn print_game_for_testing(&self) {
        eprintln!("{} {}", self.map.width, self.map.height);
        eprintln!("{}", self.regions.len());

        for row in self.map.map.iter() {
            let mut s = String::new();
            for square in row.iter() {
                let s_type = match square.square_type {
                    SquareType::Plains => "P",
                    SquareType::River => "R",
                    SquareType::Mountains => "M",
                    SquareType::Poi => "X",
                    SquareType::Town(t) => &t.0.to_string(),
                    SquareType::Inked => panic!(),
                    SquareType::Tracks(_) => panic!(),
                };

                s += &format!("{}-{}", square.region_id, s_type)
            }
            s.pop();
            eprintln!("{}", s);
        }

        eprintln!("---");

        for town in self.towns.iter() {
            let connections = town
                .desired_connections_iter()
                .map(|id| id.0.to_string())
                .join("-");
            eprintln!("{},{},{}", town.id.0, town.coord, connections);
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct TownID(pub usize);

#[derive(Clone, Copy)]
pub struct Town {
    pub id: TownID,
    pub coord: Coord,
    pub are_desired_connections: u16,
}

impl Town {
    pub fn get() -> Self {
        let inputs = get_input_vector!();

        let desired_connections_str = inputs[3].trim();

        let mut are_desired_connections = 0;

        if desired_connections_str != "x" {
            for x in inputs[3].trim().split(",") {
                are_desired_connections ^= 1 << parse_usize!(x);
            }
        };

        Self {
            id: TownID(parse_usize!(inputs[0])),
            coord: Coord::from_i16_unsafe(parse_i16!(inputs[1]), parse_i16!(inputs[2])),
            are_desired_connections,
        }
    }

    pub fn is_desired_connection(&self, other: &TownID) -> bool {
        self.are_desired_connections & (1 << other.0) != 0
    }

    pub fn desired_connections_iter(&self) -> impl Iterator<Item = TownID> {
        // There are max 12 towns
        (0..12).filter_map(|i| {
            if self.are_desired_connections & (1 << i) != 0 {
                Some(TownID(i))
            } else {
                None
            }
        })
    }
}

impl PartialEq for Town {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Town {}

#[derive(PartialEq, Eq, Clone, Copy)]
pub struct AStarState {
    h_score: u16,
    g_score: u16,
    node_weight: u16,
    node: Coord,
    prev_node: Option<Coord>,
    direction_score: u16,
}

impl AStarState {
    pub fn new(
        h_score: u16,
        g_score: u16,
        node_weight: u16,
        node: Coord,
        prev_node: Option<Coord>,
        direction_score: u16,
    ) -> Self {
        Self {
            h_score,
            g_score,
            node_weight,
            node,
            prev_node,
            direction_score,
        }
    }

    pub fn f_score(&self) -> u16 {
        self.h_score + self.g_score
    }
}

// For binary heap. f_score reversed, direction score not reversed.
impl Ord for AStarState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_score()
            .cmp(&self.f_score())
            .then_with(|| other.direction_score.cmp(&self.direction_score))
    }
}

impl PartialOrd for AStarState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct AStar {
    // None means it is not buildable (town, track, inked, fairies ate it, ...)
    map: Map2D<Option<AStarState>>,
}

impl AStar {
    pub fn new(map: &Map2D<Square>) -> Self {
        let mut a_star_map = Map2D::new([[None; 30]; 20], map.width, map.height);

        for (y, row) in map.map.iter().enumerate() {
            for (x, square) in row.iter().enumerate() {
                let coord = Coord::new(x, y);
                a_star_map[coord] = if square.is_buildable_or_reusable() {
                    Some(AStarState::new(
                        u16::MAX,
                        u16::MAX,
                        square.track_cost(),
                        Coord::new(x, y),
                        None,
                        0,
                    ))
                } else {
                    None
                }
            }
        }

        Self { map: a_star_map }
    }

    pub fn do_it(&self, start: Coord, goal: Coord) -> Option<Path> {
        let mut open_set = BinaryHeap::new();
        let mut map = self.map.clone();
        let start_state = AStarState::new(self.heuristic(&start, &goal), 0, 0, start, None, 0);
        map[start] = Some(start_state);
        map[goal] = Some(AStarState::new(0, u16::MAX, 0, goal, None, 0));

        open_set.push(start_state);

        while let Some(current_state) = open_set.pop() {
            if current_state.g_score > map[current_state.node].unwrap().g_score {
                continue;
            }
            if current_state.node == goal {
                return Some(Path::new(
                    current_state.g_score,
                    self.reconstruct_path(&map, current_state.node),
                ));
            }

            for (neighbor_priority, neighbor_coordinate) in map
                .get_neighboring_coordinates(current_state.node)
                .into_iter()
                .enumerate()
            {
                if let Some(mut neighbor_state) = map[neighbor_coordinate] {
                    let tentative_g_score = current_state.g_score + neighbor_state.node_weight;

                    if tentative_g_score < neighbor_state.g_score {
                        neighbor_state.h_score = self.heuristic(&neighbor_coordinate, &goal);
                        neighbor_state.g_score = tentative_g_score;
                        neighbor_state.prev_node = Some(current_state.node);
                        neighbor_state.direction_score = neighbor_priority as u16;

                        open_set.push(neighbor_state);
                        map[neighbor_coordinate] = Some(neighbor_state);
                    }
                }
            }
        }

        None
    }

    pub fn heuristic(&self, start: &Coord, goal: &Coord) -> u16 {
        (start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y)) as u16
    }

    pub fn reconstruct_path(
        &self,
        came_from: &Map2D<Option<AStarState>>,
        mut current: Coord,
    ) -> Vec<Coord> {
        let mut path = vec![current];

        loop {
            match came_from[current] {
                Some(prev_state) => {
                    if let Some(prev_node) = prev_state.prev_node {
                        path.push(prev_node);
                        current = prev_node;
                    } else {
                        break;
                    }
                }
                None => panic!("Well, that shouldn't happen"),
            }
        }
        path.reverse();
        path
    }
}

fn calculate_path_points(path: &[Coord], map: &Map2D<Square>) -> i16 {
    path.iter()
        .map(|coordinate| match map[*coordinate].square_type {
            SquareType::Tracks(PlayerType::Foe) => -1,
            SquareType::Tracks(PlayerType::Neutral) => 0,
            SquareType::Inked => panic!("Can't build on inked squares"),
            _ => 1,
        })
        .sum()
}

fn calculate_expected_score(
    map: &Map2D<Square>,
    towns: &[Town],
    new_track: Option<Coord>,
) -> (usize, usize) {
    let mut my_total_score = 0;
    let mut foe_total_score = 0;

    for town in towns.iter() {
        let n_desired_connections = town.desired_connections_iter().collect_vec().len();
        if n_desired_connections == 0 {
            continue;
        }
        let mut n_connections_found = 0;
        // let mut queue = VecDeque::from([(town.coord, 0, 0)]);
        let mut queue = [(Coord::new(0, 0), 0, 0); 400];
        let mut head = 0;
        let mut tail = 0;

        queue[tail] = (town.coord, 0, 0);
        tail += 1;

        let mut visited: Map2D<bool> = Map2D::new([[false; 30]; 20], map.width, map.height);

        while head < tail {
            let (coord, my_score, foe_score) = queue[head];
            head += 1;
            if visited[coord] {
                continue;
            }

            visited[coord] = true;

            let mut my_extra_score = 0;
            let mut foe_extra_score = 0;

            let square_type = if new_track == Some(coord) {
                SquareType::Tracks(PlayerType::Me)
            } else {
                map[coord].square_type
            };

            match &square_type {
                SquareType::Town(other_town_id) if town.is_desired_connection(other_town_id) => {
                    // eprintln!("Got from town {} to town {}, adding scores {} and {}", town.id.0, other_town.id.0, my_score, foe_score);
                    my_total_score += my_score;
                    foe_total_score += foe_score;
                    n_connections_found += 1;
                    if n_connections_found == n_desired_connections {
                        break;
                    }
                }
                SquareType::Tracks(track) => match track {
                    PlayerType::Me => my_extra_score = 1,
                    PlayerType::Foe => foe_extra_score = 1,
                    _ => {}
                },
                SquareType::Town(_) => {}
                _ => continue,
            }

            for (dx, dy) in DIRECTIONS {
                let nx = coord.x as i16 + dx;
                let ny = coord.y as i16 + dy;

                if nx >= 0 && nx < map.width as i16 && ny >= 0 && ny < map.height as i16 {
                    let neighbor = Coord::new(nx as usize, ny as usize);
                    if visited[neighbor] {
                        continue;
                    }

                    if !matches!(
                        map[neighbor].square_type,
                        SquareType::Town(_) | SquareType::Tracks(_)
                    ) {
                        // Technically redundant, but this is a good one for performance's sake.
                        continue;
                    }

                    queue[tail] = (
                        neighbor,
                        my_score + my_extra_score,
                        foe_score + foe_extra_score,
                    );

                    tail += 1;
                }
            }
        }
    }

    (my_total_score, foe_total_score)
}

const TURN_COUNT: usize = 4; // TODO: check what happens if this is higher/lower
const CHROMOSOME_SIZE: usize = 3 * TURN_COUNT;
const POPULATION_SIZE: usize = 80;
const GENERATIONS: usize = 100;

type TrackArray = [Coord; CHROMOSOME_SIZE];

fn evaluate_chromosome(track_array: &TrackArray, game: &Game, map: &mut Map2D<Square>) -> isize {
    // TODO: rewrite calculate_placement_squares_from_path to avoid this
    //  and the grossness of the remove below.
    let mut tracks = track_array.to_vec();

    let mut result = 0_isize;
    let mut original_squares = [None; 3 * TURN_COUNT];
    let mut tracks_on_path = 0;

    for i in 0..TURN_COUNT {
        let mut ink_budget = 3;

        let (next_coordinates, n_coordinates) =
            game.calculate_placement_squares_from_path(&tracks, &mut ink_budget);

        for (j, coord) in next_coordinates[..n_coordinates].iter().enumerate() {
            original_squares[i * 3 + j] = Some((*coord, map[*coord]));

            map[*coord].update_tracks(PlayerType::Me);

            if game.is_part_of_not_active_shortest_path[coord] {
                tracks_on_path += 1;
            }
        }

        tracks = tracks
            .iter()
            .filter(|coord| !next_coordinates.contains(coord))
            .cloned()
            .collect();

        let (my_total_score, foe_total_score) = calculate_expected_score(map, &game.towns, None);
        result += my_total_score as isize - foe_total_score as isize;
    }

    for (coord, original_square) in original_squares.iter().rev().flatten() {
        // In case we have repeats
        map[*coord] = *original_square;
    }

    result * 100 + tracks_on_path
}

fn get_best_tracks_genetic_algorithm(
    all_buildable_coords: &[Coord],
    game: &Game,
    best_old_population: Vec<TrackArray>,
) -> ((TrackArray, isize), Vec<(TrackArray, isize)>) {
    let mut map_copy = game.map.clone(); // This is the only time we're going to clone this!

    let default = all_buildable_coords[0];
    eprintln!("Default coordinate is: {:?}", default);

    let mut best_population_scored: Vec<(TrackArray, isize)> = vec![];

    let start_time = Instant::now();
    let timeout_ms = if game.turn == 1 { 900 } else { 40 };

    let mut rng = StdRng::from_seed([42; 32]);

    let uniform_in_chromosome = rand::distr::Uniform::try_from(0..CHROMOSOME_SIZE).unwrap();
    let uniform_buildable_coord =
        rand::distr::Uniform::try_from(0..all_buildable_coords.len()).unwrap();

    let mut generation = 0;
    let mut population = best_old_population;

    let existing_size = population.len();

    for _ in existing_size..POPULATION_SIZE {
        let new_chromosome_option: Option<[Coord; CHROMOSOME_SIZE]> =
            all_buildable_coords.choose_multiple_array(&mut rng);
        if let Some(new_chromosome) = new_chromosome_option {
            population.push(new_chromosome);
        } else if all_buildable_coords.len() < CHROMOSOME_SIZE {
            // We don't have enough possible coordinates, so we just repeat.
            let mut new_chromosome = all_buildable_coords.to_vec();
            new_chromosome.shuffle(&mut rng);

            let mut newer_chromosome = [all_buildable_coords[0]; CHROMOSOME_SIZE];

            newer_chromosome[0..new_chromosome.len()].copy_from_slice(&new_chromosome);

            for i in new_chromosome.len()..CHROMOSOME_SIZE {
                newer_chromosome[i] = new_chromosome[i % new_chromosome.len()];
            }

            population.push(newer_chromosome)
        } else {
            panic!("Couldn't make an array out of {all_buildable_coords:?}");
        }
    }

    let nothing_move = [default; CHROMOSOME_SIZE];
    let default_score = evaluate_chromosome(&nothing_move, game, &mut map_copy);
    eprintln!("Comparing to default score of {default_score} over {TURN_COUNT} turns");

    let mut best_of_the_best = (nothing_move, 0);

    while game.turn == 1 || generation < GENERATIONS {
        if start_time.elapsed().as_millis() >= timeout_ms {
            eprintln!("Timeout at generation {generation} starting point!");
            break;
        }

        let mut best = ([default; CHROMOSOME_SIZE], 0);
        let mut second_best = ([default; CHROMOSOME_SIZE], 0);

        best_population_scored.clear();

        for chromosome in population.iter() {
            // eprintln!("{:?}", chromosome.len());
            let fitness = evaluate_chromosome(chromosome, game, &mut map_copy) - default_score;

            if fitness > best.1 {
                second_best = best;
                best = (*chromosome, fitness);
            } else if fitness > second_best.1 {
                second_best = (*chromosome, fitness);
            }

            best_population_scored.push((*chromosome, fitness))
        }

        // eprintln!("Generation {generation} has best solution {:?}", best.1);
        generation += 1;

        if best.1 > best_of_the_best.1 {
            // eprintln!("Well, shit, I actually found a good chromosome! ({best:?})");
            best_of_the_best = best;
        }

        population.clear();

        population.push(best.0);
        population.push(second_best.0);
        population.push(best_of_the_best.0);

        // If we want to weight by 'item.1 as usize + offset'
        let min_score = best_population_scored
            .iter()
            .map(|(_, fitness)| *fitness)
            .min()
            .unwrap_or(0);
        let offset = if min_score >= 0 { 1 } else { 1 - min_score } as usize;

        for _ in 0..(POPULATION_SIZE / 2 - 1_usize) {
            let cross_point = rng.sample(uniform_in_chromosome);

            let parent_1 = &best_population_scored
                .choose_weighted(&mut rng, |item| item.1 as usize + offset)
                .unwrap();
            let parent_2 = &best_population_scored
                .choose_weighted(&mut rng, |item| item.1 as usize + offset)
                .unwrap();

            // eprintln!("{parent_1:?}, {parent_2:?}...");

            let mut new_chromosome_1 = parent_1.0;
            new_chromosome_1[cross_point..CHROMOSOME_SIZE]
                .copy_from_slice(&parent_2.0[cross_point..CHROMOSOME_SIZE]);

            let mut new_chromosome_2 = parent_2.0;
            new_chromosome_2[cross_point..CHROMOSOME_SIZE]
                .copy_from_slice(&parent_1.0[cross_point..CHROMOSOME_SIZE]);

            let mutation_point = uniform_in_chromosome.sample(&mut rng);
            let idx = rng.sample(uniform_buildable_coord);
            new_chromosome_1[mutation_point] = all_buildable_coords[idx];

            let mutation_point = uniform_in_chromosome.sample(&mut rng);
            let idx = rng.sample(uniform_buildable_coord);
            new_chromosome_2[mutation_point] = all_buildable_coords[idx];

            population.push(new_chromosome_1);
            population.push(new_chromosome_2);
        }
    }

    eprintln!(
        "Solution score with {} after {} generations is the winner!",
        best_of_the_best.1, generation
    );
    eprintln!("Solution is {:?}", best_of_the_best.0);
    (best_of_the_best, best_population_scored)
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
        let turn_start = Instant::now();
        let my_score = get_input!(usize);
        let foe_score = get_input!(usize);
        me.update_score(my_score);
        foe.update_score(foe_score);

        game.get_turn_info(&me, &foe);
        eprintln!(
            "Getting turn info took {} ms",
            turn_start.elapsed().as_millis()
        );

        let real_turn_start = Instant::now();
        // This is so fast, might as well
        game.find_shortest_paths_between_all_towns();
        let shorest_paths_end = real_turn_start.elapsed().as_millis();
        eprintln!("Recalculating cheapest paths took {} ms", shorest_paths_end,);

        // eprintln!(
        //     "Expected extra score at previous round: {:?}",
        //     calculate_expected_score(&game.map, &game.towns, None)
        // );

        let mut placement_moves = game.calculate_track_placement_actions(&real_turn_start);
        let placement_moves_end = real_turn_start.elapsed().as_millis();
        eprintln!(
            "Calculating placement moves took {} ms",
            placement_moves_end - shorest_paths_end,
        );

        let disruption_move = game.calculate_best_disruption(&real_turn_start);
        let disruption_moves_end = real_turn_start.elapsed().as_millis();
        eprintln!(
            "Calculating disruption moves took {} ms",
            disruption_moves_end - placement_moves_end,
        );

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");

        // AUTOPLACE x1 y1 x2 y2 | PLACE_TRACKS x y | DISRUPT regionId | MESSAGE text
        let mut actions = vec![];

        actions.append(&mut placement_moves);

        if let Some(disruption_move) = disruption_move {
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
