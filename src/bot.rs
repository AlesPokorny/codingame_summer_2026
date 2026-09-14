#![allow(dead_code)]

use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::fmt::{Debug, Display};
use std::io;
use std::ops::{Index, IndexMut};
use std::time::Instant;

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
pub struct BitMap(Vec<u32>);

impl BitMap {
    pub fn new(height: usize) -> Self {
        Self(vec![0; height])
    }

    pub fn get(&self, index: &Coord) -> bool {
        (self.0[index.y] & (1 << index.x)) != 0
    }

    pub fn set(&mut self, index: &Coord, value: bool) {
        if value {
            self.set_one(index)
        } else {
            self.set_zero(index)
        }
    }

    pub fn set_one(&mut self, index: &Coord) {
        self.0[index.y] |= 1 << index.x;
    }

    pub fn set_zero(&mut self, index: &Coord) {
        self.0[index.y] &= !(1 << index.x);
    }

    pub fn intersects(&self, rhs: &BitMap) -> bool {
        self.0.iter().zip(&rhs.0).map(|(x, y)| x & y).any(|x| x > 0)
    }
}

#[derive(Clone)]
pub struct Map2D<T>(pub Vec<Vec<T>>);

impl<T> Map2D<T> {
    pub fn new(map: Vec<Vec<T>>) -> Self {
        Map2D(map)
    }

    pub fn width(&self) -> usize {
        self.0[0].len()
    }

    pub fn height(&self) -> usize {
        self.0.len()
    }

    pub fn get_neighboring_coordinates(&self, coordinate: Coord) -> Vec<Coord> {
        let mut result: Vec<Coord> = Vec::with_capacity(4);

        let x = coordinate.x as i16;
        let y = coordinate.y as i16;

        for (dy, dx) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let new_x = x + dx;
            let new_y = y + dy;

            if let Ok(neighboring_coord) =
                Coord::from_numeric(new_x, new_y, self.width() as i16, self.height() as i16)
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
        &self.0[index.y][index.x]
    }
}

impl<T> Index<&Coord> for Map2D<T> {
    type Output = T;
    fn index(&self, index: &Coord) -> &Self::Output {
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

#[derive(Clone)]
pub struct Path {
    ink_cost: u16,
    path: Vec<Coord>,
    bit_path: BitMap,
}

impl Path {
    pub fn new(ink_cost: u16, path: Vec<Coord>, map_height: usize) -> Self {
        let mut bit_path = BitMap::new(map_height);

        for coordinate in path.iter() {
            bit_path.set_one(coordinate);
        }

        Self {
            ink_cost,
            path,
            bit_path,
        }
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

    pub fn intersects_bitmap(&self, bit_path: &BitMap) -> bool {
        self.bit_path.intersects(bit_path)
    }
}

pub struct Game {
    pub map: Map2D<Square>,
    pub regions: Vec<Region>,
    pub active_connections: Vec<Vec<Option<i16>>>,
    pub enemy_tracks: Vec<Coord>,
    pub towns: Vec<Town>,
    pub desired_connections: Vec<(TownID, TownID)>,
    pub shortest_paths: Vec<Vec<Option<Path>>>,
}

impl Game {
    pub fn get_new(width: i16, height: i16) -> Self {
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
            desired_connections: Vec::new(),
            shortest_paths: Vec::new(),
        }
    }

    pub fn add_town_to_map(&mut self, town: &Town) {
        let region_id = self.map[town.coord].region_id;

        self.map[town.coord].change_type(SquareType::Town(town.id));

        if let Some(region) = self.regions.get_mut(region_id) {
            region.instability = 4;
        }
    }

    pub fn get_turn_info(&mut self, me: &Player, foe: &Player) -> BitMap {
        let mut active_connections = vec![vec![None; self.towns.len()]; self.towns.len()];
        let mut enemy_tracks = Vec::with_capacity(self.enemy_tracks.len());

        let mut newly_inked_squares = BitMap::new(self.map.height());
        for y in 0..self.map.height() {
            for x in 0..self.map.width() {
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
                    if !matches!(&self.map[coord].square_type, SquareType::Inked) {
                        newly_inked_squares.set_one(&coord);
                    }
                    self.map[coord].change_type(SquareType::Inked);
                    continue;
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

        newly_inked_squares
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

        for (from, to) in self.desired_connections.iter() {
            self.shortest_paths[from.0][to.0] =
                a_star.do_it(self.towns[from.0].coord, self.towns[to.0].coord);
        }
    }

    pub fn recalculate_disrupted_paths(&mut self, newly_inked_squares: BitMap) {
        let a_star = AStar::new(&self.map);

        for (from, to) in self.desired_connections.iter() {
            // if there was no possible path before, there can't be one now
            if let Some(old_path) = &self.shortest_paths[from.0][to.0]
                && old_path.intersects_bitmap(&newly_inked_squares)
            {
                self.shortest_paths[from.0][to.0] =
                    a_star.do_it(self.towns[from.0].coord, self.towns[to.0].coord);
            }
        }
    }

    pub fn calculate_track_placement_actions(&self) -> Vec<Action> {
        let mut placement_coordinates = Vec::new();
        let best_paths = self.choose_best_track_placement_paths();

        let mut ink_budget = 3;

        for path in best_paths {
            placement_coordinates
                .append(&mut self.calculate_placement_squares_from_path(&path, &mut ink_budget));
            if ink_budget <= 0 {
                break;
            }
        }

        if !placement_coordinates.is_empty() {
            return Action::placements_from_coordinate_vec(placement_coordinates);
        }

        eprintln!("Resorting to a tile, any tile...");
        let mut fallback_map = self.map.clone();

        let mut placement_coordinates = vec![];
        let mut remaining_inkpoints = 3_i16;

        while remaining_inkpoints > 0 {
            // Find the one track that will give you the highest score
            let mut best_score = 0;
            let mut best_coordinate = None;

            for x in 0..self.map.width() {
                for y in 0..self.map.height() {
                    let new_coord = Coord::new(x, y);
                    match fallback_map[new_coord].square_type {
                        SquareType::Plains | SquareType::River | SquareType::Mountains => {}
                        _ => continue,
                    }

                    let mut new_map = fallback_map.clone();
                    new_map[new_coord].square_type = SquareType::Tracks(PlayerType::Me);
                    let new_score = calculate_expected_score(&new_map, &self.towns);

                    if new_score.0 - new_score.1 > best_score
                        && remaining_inkpoints - fallback_map[new_coord].track_cost() as i16 > 0
                    {
                        best_score = new_score.0 - new_score.1;
                        best_coordinate = Some(new_coord);
                    }
                }
            }

            if let Some(coordinate) = best_coordinate {
                placement_coordinates.push(coordinate);
                remaining_inkpoints -= fallback_map[coordinate].track_cost() as i16;
                fallback_map[coordinate].square_type = SquareType::Tracks(PlayerType::Me);
            } else {
                break;
            }
        }

        Action::placements_from_coordinate_vec(placement_coordinates)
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

    pub fn choose_best_track_placement_paths(&self) -> Vec<Vec<Coord>> {
        self.desired_connections
            .iter()
            .filter_map(|(from, to)| {
                self.shortest_paths[from.0][to.0]
                    .as_ref()
                    .filter(|p| p.is_active(from, to, &self.active_connections))
            })
            .sorted_by_key(|path| {
                let mut new_map = self.map.clone();

                for coord in &path.path {
                    new_map[*coord].square_type = SquareType::Tracks(PlayerType::Me);
                }

                let expected_score = calculate_expected_score(&new_map, &self.towns);

                (
                    path.path.len(),
                    path.ink_cost,
                    expected_score.1 - expected_score.0,
                )
            })
            .map(|path| path.path.clone())
            .collect_vec()
    }

    pub fn calculate_placement_squares_from_path(
        &self,
        path: &Vec<Coord>,
        ink_budget: &mut i16,
    ) -> Vec<Coord> {
        let mut placements: Vec<Coord> = Vec::with_capacity(3);

        for coordinate in path {
            let square = &self.map[coordinate];
            match square.square_type {
                SquareType::Tracks(_) | SquareType::Town(_) => continue,
                SquareType::Inked => panic!("Cant place on destroyed square. How did we get here?"),
                _ => {}
            }
            let track_cost = square.track_cost() as i16;
            if track_cost <= *ink_budget {
                placements.push(*coordinate);
                *ink_budget -= track_cost;

                if *ink_budget < 0 {
                    break;
                }
            }
        }

        placements
    }

    pub fn calculate_best_disruption(&self) -> Option<Action> {
        let regions_to_disrupt = self
            .regions
            .iter()
            .enumerate()
            .filter(|(_, region)| region.is_inkable())
            .sorted_by_key(|(_, region)| {
                let mut enemy_tracks_count = 0;
                let mut score = 0;
                for coord in region.coords.iter() {
                    match self.map[coord].square_type {
                        SquareType::Tracks(owner) => match owner {
                            PlayerType::Me => score -= 1,
                            PlayerType::Foe => {
                                score += 1;
                                enemy_tracks_count += 1;
                            }
                            PlayerType::Neutral => enemy_tracks_count += 1,
                        },
                        _ => continue,
                    }
                }
                (-enemy_tracks_count, -region.instability, -score)
            })
            .collect_vec();
    fn calculate_best_disruption(&self, paths: &[Path]) -> Option<Action> {
        let regions_to_disrupt = self
            .regions
            .iter()
            .enumerate()
            .filter(|(region_id, region)| region.is_inkable())
            .sorted_by_key(|(region_id, region)| {
                let mut new_map = self.map.clone();

                for coord in region.coords.iter() {
                    new_map[*coord].square_type = SquareType::Inked;
                }

                let score = calculate_expected_score(&new_map, &self.towns);
                (score.1 - score.0, -region.instability)
            })
            .collect_vec();

        if !regions_to_disrupt.is_empty() {
            return Some(Action::DisruptRegion(regions_to_disrupt[0].0));
        }

        let paths_to_disrupt = self
            .desired_connections
            .iter()
            .filter_map(|(from, to)| {
                if let Some(p) = &self.shortest_paths[from.0][to.0] {
                    if let Some(active_points) = p.active_points(from, to, &self.active_connections)
                        && active_points.is_negative()
                    {
                        Some((active_points, p))
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .sorted_by_key(|(points, _)| *points)
            .collect_vec();

        for (_, path) in paths_to_disrupt {
            let mut best_disruption = (i16::MIN, None);
            for coordinates in path.path.iter() {
                let region = &self.regions[self.map[*coordinates].region_id];
                if region.is_inkable() && region.instability > best_disruption.0 {
                    best_disruption = (
                        region.instability,
                        Some(Action::DisruptTracks(*coordinates)),
                    )
                }
            }

            if best_disruption.1.is_some() {
                return best_disruption.1;
            }
        }

        let mut best_disruption = (i16::MIN, None);

        for coordinates in self.enemy_tracks.iter() {
            let region = &self.regions[self.map[*coordinates].region_id];
            if region.is_inkable() && region.instability > best_disruption.0 {
                best_disruption = (
                    region.instability,
                    Some(Action::DisruptTracks(*coordinates)),
                )
            }
        }

        best_disruption.1
    }

    pub fn print_map(&self) {
        for row in self.map.0.iter() {
            let mut row_s = "".to_owned();
            for square in row {
                row_s += square.to_string().as_str();
            }
            eprintln!("{}", row_s);
        }
    }

    pub fn print_game_for_testing(&self) {
        eprintln!("{} {}", self.map.width(), self.map.height());
        eprintln!("{}", self.regions.len());

        for row in self.map.0.iter() {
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
            .then_with(|| self.direction_score.cmp(&other.direction_score))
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
        let a_star_map = map
            .0
            .iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, square)| {
                        if square.is_buildable_or_reusable() {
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
                    })
                    .collect()
            })
            .collect();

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
                    self.map.height(),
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

fn calculate_expected_score(map: &Map2D<Square>, towns: &[Town]) -> (usize, usize) {
    let mut my_total_score = 0;
    let mut foe_total_score = 0;

    for town in towns.iter() {
        let mut queue = VecDeque::from([(town.coord, 0, 0)]);
        let mut visited: Map2D<bool> = Map2D::new(vec![vec![false; map.width()]; map.height()]);

        while let Some((coord, my_score, foe_score)) = queue.pop_front() {
            if visited[coord] {
                continue;
            }

            visited[coord] = true;

            let mut my_extra_score = 0;
            let mut foe_extra_score = 0;

            match &map[coord].square_type {
                SquareType::Town(other_town_id) if town.is_desired_connection(other_town_id) => {
                    // eprintln!("Got from town {} to town {}, adding scores {} and {}", town.id.0, other_town.id.0, my_score, foe_score);
                    my_total_score += my_score;
                    foe_total_score += foe_score;
                }
                SquareType::Tracks(track) => match track {
                    PlayerType::Me => my_extra_score = 1,
                    PlayerType::Foe => foe_extra_score = 1,
                    _ => {}
                },
                SquareType::Town(_) => {}
                _ => continue,
            }

            for neighbor in map.get_neighboring_coordinates(coord) {
                if visited[neighbor] {
                    continue;
                }

                if map[neighbor].square_type == SquareType::Inked {
                    // Technically redundant, but this is a good one for performance's sake.
                    continue;
                }

                queue.push_back((
                    neighbor,
                    my_score + my_extra_score,
                    foe_score + foe_extra_score,
                ));
            }
        }
    }

    (my_total_score, foe_total_score)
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
    game.find_shortest_paths_between_all_towns();

    // game loop
    loop {
        let my_score = get_input!(usize);
        let foe_score = get_input!(usize);
        me.update_score(my_score);
        foe.update_score(foe_score);

        let newly_inked_squares = game.get_turn_info(&me, &foe);
        let duration_after_getting_turn_info = turn_start.elapsed().as_millis();
        game.recalculate_disrupted_paths(newly_inked_squares);

        let turn_start = Instant::now();

        // eprintln!(
        //     "Expected extra score at previous round: {:?}",
        //     calculate_expected_score(&game.map, &game.towns)
        // );

        let mut placement_moves = game.calculate_track_placement_actions();
        let disruption_move = game.calculate_best_disruption();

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

        eprintln!(
            "Turn took {} ms, out of which {} ms was getting turn info",
            turn_start.elapsed().as_millis(),
            duration_after_getting_turn_info
        );
        println!("{}", actions_string);
    }
}
