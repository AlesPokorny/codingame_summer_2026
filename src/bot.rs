#![allow(dead_code)]
#![allow(unused_variables)]

use std::io;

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

enum SquareType {
    Plains,
    River,
    Mountains,
    Poi,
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
    kind: SquareType,
}

impl Square {
    fn get() -> Self {
        let square_inputs = get_input_vector!();
        Self {
            region_id: parse_number!(square_inputs[0]),
            kind: SquareType::from(&square_inputs[1]),
        }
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
}

/**
 * Connect towns with your train tracks and disrupt the opponent's.
 **/
pub fn main() {
    let my_id = get_input!(i16);
    let width = get_input!(i16);
    let height = get_input!(i16);
    let map = Map2D::get_new(width, height);

    let town_count = get_input!(i16);
    for i in 0..town_count as usize {
        let inputs = get_input_vector!();
        let town_id = parse_number!(inputs[0]);
        let town_x = parse_number!(inputs[1]);
        let town_y = parse_number!(inputs[2]);
        let desired_connections = inputs[3].trim().to_string(); // comma-separated town ids e.g. 0,1,2,3
    }

    // game loop
    loop {
        let my_score = get_input!(i16);
        let foe_score = get_input!(i16);
        for i in 0..height as usize {
            for j in 0..width as usize {
                let inputs = get_input_vector!();
                let tracks_owner = parse_number!(inputs[0]);
                let instability = parse_number!(inputs[1]); // region inked (destroyed) when this >= 3.
                let inked = parse_number!(inputs[2]); // true if region is destroyed.
                let part_of_active_connections = inputs[3].trim().to_string(); // if this cell is part of one or more railway connections, this will be town ids (separated by -) in a list separated by commas. e.g. 0-1,1-2,1-3. "x" otherwise.
            }
        }

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");

        // AUTOPLACE x1 y1 x2 | PLACE_TRACKS x y | DISRUPT regionId | MESSAGE text
        println!("WAIT");
    }
}
