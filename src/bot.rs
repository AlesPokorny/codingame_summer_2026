#![allow(dead_code)]
#![allow(unused_variables)]

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::fmt::{Debug, Display};
use std::hash::{Hash, Hasher};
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
                format!("PLACE_TRACKS {}", coordinates)
            }
            Self::AutoPlace(from, to) => {
                format!("AUTOPLACE {} {}", from, to)
            }
            Self::DisruptTracks(coordinates) => {
                format!("DISRUPT {}", coordinates)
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

    fn track_cost(&self) -> u16 {
        match self.square_type {
            SquareType::Tracks(_) => 0,
            SquareType::Plains => 1,
            SquareType::River => 2,
            SquareType::Mountains => 3,
            SquareType::Poi => 3,
            _ => u16::MAX,
        }
    }

    fn is_buildable_or_reusable(&self) -> bool {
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
struct Coord {
    x: usize,
    y: usize,
}

impl Coord {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    fn from_numeric<T>(x: T, y: T, max_x: T, max_y: T) -> Result<Self, OutOfBoundsError>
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

#[derive(Clone)]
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

    fn get_neighboring_coordinates(&self, coordinate: Coord) -> Vec<Coord> {
        let mut result: Vec<Coord> = Vec::with_capacity(4);

        let x = coordinate.x as i16;
        let y = coordinate.y as i16;

        for (dx, dy) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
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

    fn get_neighboring_coordinates_and_values(&self, coordinate: Coord) -> Vec<(Coord, &T)> {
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct Town1D<T>(Vec<T>);

impl<T> Town1D<T> {
    fn new(town_vector: Vec<T>) -> Self {
        Town1D(town_vector)
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

// TODO: maybe switch to indexing by TownID.
impl<T> Index<usize> for Town1D<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<T> IndexMut<usize> for Town1D<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl Hash for Town1D<bool> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.into_u16().hash(state);
    }
}

impl Town1D<bool> {
    fn into_u16(&self) -> u16 {
        self
            .0
            .iter()
            .rev()
            .fold(0, |acc, &b| acc << 1 | b as u16)
    }
    
    fn join_with_other(&self, other: Town1D<bool>) -> Town1D<bool> {
        Self::new(
            self.0.iter().zip(other.0.iter()).map(|(this_b, other_b)| *this_b || *other_b ).collect_vec()
        )
    }
}


struct Game {
    map: Map2D<Square>,
    regions: Vec<Region>,
    active_connections: Town1D<Town1D<bool>>,
    tracks: Vec<(Coord, Town1D<bool>)>,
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
            active_connections: Town1D::new(vec![]),
            tracks: Vec::new(),
            enemy_tracks: Vec::new(),
            towns: vec![],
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
        let mut active_connections = Town1D::new(vec![Town1D::new(vec![false; self.towns.len()]); self.towns.len()]);
        let mut tracks = Vec::with_capacity(self.tracks.len());
        let mut enemy_tracks = Vec::with_capacity(self.enemy_tracks.len());
        for y in 0..self.map.height() {
            for x in 0..self.map.width() {
                let inputs = get_input_vector!();
                let tracks_owner = parse_i16!(inputs[0]);

                let instability = parse_i16!(inputs[1]); // region inked (destroyed) when this >= 3.
                let inked = parse_i16!(inputs[2]); // true if region is destroyed.

                // if this cell is part of one or more railway connections, this will be town ids (separated by -) in a list separated by commas. e.g. 0-1,1-2,1-3. "x" otherwise.
                let part_of_active_connections_str: &str = inputs[3].trim();
                let mut connected_towns = vec![false; self.towns.len()];
                
                if part_of_active_connections_str != "x" {
                    let part_of_active_connections = part_of_active_connections_str
                        .split(",")
                        .map(|x| x.split("-").map(|x| parse_usize!(x)).collect_vec())
                        .collect_vec();

                    for active_connection in part_of_active_connections {
                        active_connections[active_connection[0]][active_connection[1]] = true;
                        active_connections[active_connection[1]][active_connection[0]] = true;

                        connected_towns[active_connection[0]] = true;
                        connected_towns[active_connection[1]] = true;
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

                    tracks.push((
                        coord,
                        Town1D::new(connected_towns),
                    ));

                    if owner == PlayerType::Foe {
                        enemy_tracks.push(coord);
                    }

                    self.map[coord].update_tracks(owner);
                }
            }
        }
        self.active_connections = active_connections;
        self.tracks = tracks;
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

    fn calculate_best_track_placement(&self) -> Option<Action> {
        let mut best_placement = (i16::MIN, None);

        let a_star = AStar::new(&self.map);

        for (i, town) in self.towns.iter().enumerate() {
            for desired_connection in town.desired_connections.iter() {
                let new_town = &self.towns[desired_connection.0];

                if self.active_connections[town.id.0][new_town.id.0] {
                    continue;
                }

                if let Some((distance, path)) = a_star.do_it(town.coord, new_town.coord) {
                    let points = calculate_path_points(&path, &self.map);
                    let profits = points - distance as i16;
                    if profits > best_placement.0 {
                        best_placement =
                            (profits, Some(Action::AutoPlace(town.coord, new_town.coord)));
                    }
                }
            }
        }

        best_placement.1
    }

    fn calculate_best_disruption(&self) -> Option<Action> {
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

    fn print_map(&self) {
        for row in self.map.0.iter() {
            let mut row_s = "".to_owned();
            for square in row {
                row_s += square.to_string().as_str();
            }
            eprintln!("{}", row_s);
        }
    }
    
    fn get_subnetworks(&self) -> Vec<(Town1D<bool>, Town1D<bool>, Vec<Coord>)> {
        let network_towns = self
            .tracks
            .iter()
            .map(|(track_coord, connected_towns)| connected_towns)
            .collect::<HashSet<_>>();
        
        let mut result = vec![]; // Per town, what's the connected towns, the desired towns, the list of coordinates.
        
        for town in self.towns.iter() {
            let mut connected = Town1D::new(vec![false; self.towns.len()]);
            connected[town.id.0] = true;
            
            let mut desired = Town1D::new(vec![false; self.towns.len()]);
            for desired_id in town.desired_connections.iter() {
                desired[desired_id.0] = true;
            }
            
            result[town.id.0] = (
                connected,
                desired,
                vec![town.coord],
            )
        }
        
        for (track_coord, connected_towns) in self.tracks.iter() {
            for (town_id, town_is_connected) in connected_towns.0.iter().enumerate() {
                
            }
        }
        
        result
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

#[derive(PartialEq, Eq, Clone, Copy)]
struct AStarState {
    h_score: u16,
    g_score: u16,
    node_weight: u16,
    node: Coord,
    prev_node: Option<Coord>,
}

impl AStarState {
    fn new(
        h_score: u16,
        g_score: u16,
        node_weight: u16,
        node: Coord,
        prev_node: Option<Coord>,
    ) -> Self {
        Self {
            h_score,
            g_score,
            node_weight,
            node,
            prev_node,
        }
    }

    fn f_score(&self) -> u16 {
        self.h_score + self.g_score
    }
}

// reversed for binaryheap
impl Ord for AStarState {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_score().cmp(&self.f_score())
    }
}

impl PartialOrd for AStarState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct AStar {
    // None means it is not buildable (town, track, inked, fairies ate it, ...)
    map: Map2D<Option<AStarState>>,
}

impl AStar {
    fn new(map: &Map2D<Square>) -> Self {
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

    fn do_it(&self, start: Coord, goal: Coord) -> Option<(u16, Vec<Coord>)> {
        let mut open_set = BinaryHeap::new();
        let mut map = self.map.clone();
        let start_state = AStarState::new(self.heuristic(&start, &goal), 0, 0, start, None);
        map[start] = Some(start_state);
        map[goal] = Some(AStarState::new(0, u16::MAX, 0, goal, None));

        open_set.push(start_state);

        while let Some(current_state) = open_set.pop() {
            if current_state.node == goal {
                return Some((
                    current_state.g_score,
                    self.reconstruct_path(&map, current_state.node),
                ));
            }

            // The borrow checker will be the death of me
            // This wouldnt be such an issue if the values werent references but then we would have to clone everything in the method of Map2D
            let neighbors = map
                .get_neighboring_coordinates_and_values(current_state.node)
                .into_iter()
                .filter_map(|(c, state)| state.as_ref().map(|s| (c, *s)))
                .collect::<Vec<(Coord, AStarState)>>();

            for (neighbor_coordinate, mut neighbor_state) in neighbors.into_iter() {
                let tentative_g_score = current_state.g_score + neighbor_state.node_weight;

                if tentative_g_score < neighbor_state.g_score {
                    neighbor_state.h_score = self.heuristic(&neighbor_coordinate, &goal);
                    neighbor_state.g_score = tentative_g_score;
                    neighbor_state.prev_node = Some(current_state.node);

                    open_set.push(neighbor_state);
                    map[neighbor_coordinate] = Some(neighbor_state);
                }
            }
        }

        None
    }

    fn heuristic(&self, start: &Coord, goal: &Coord) -> u16 {
        (start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y)) as u16
    }

    fn reconstruct_path(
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

        let placement_move = game.calculate_best_track_placement();
        let disruption_move = game.calculate_best_disruption();

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");

        // AUTOPLACE x1 y1 x2 y2 | PLACE_TRACKS x y | DISRUPT regionId | MESSAGE text
        let mut actions = vec![];

        if let Some(placement_move) = placement_move {
            actions.push(placement_move);
        }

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

        eprintln!("Turn took {} ms", turn_start.elapsed().as_millis());
        println!("{}", actions_string);
    }
}
