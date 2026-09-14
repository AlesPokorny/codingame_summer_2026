#![allow(dead_code)]
#![allow(unused_variables)]

#[cfg(test)]
mod tests {
    use crate::bot::*;
    use itertools::Itertools;
    use std::{
        fs::File,
        io::{BufReader, prelude::*},
        path::Path,
    };

    fn lines_from_file(filename: impl AsRef<Path>) -> Vec<String> {
        let file = File::open(filename).expect("Can't find the file");
        let buf = BufReader::new(file);
        buf.lines()
            .map(|l| l.expect("Could not parse line"))
            .collect()
    }

    fn init_game(data: Vec<String>) -> Game {
        let (w, h) = data[0].split_once(" ").unwrap();
        let width = w.parse::<usize>().unwrap();
        let height = h.parse::<usize>().unwrap();
        let n_regions = data[1].parse::<usize>().unwrap();

        let mut regions = vec![Region::empty(); n_regions];

        let mut map = Vec::new();
        for y in 0..height {
            let row = &data[y + 2];
            let parsed_row = row
                .split(",")
                .enumerate()
                .map(|(x, square_str)| {
                    let ss = square_str.split_once("-").unwrap();
                    let region_id = ss.0.parse::<usize>().unwrap();
                    let square_type = match ss.1 {
                        "P" => SquareType::Plains,
                        "R" => SquareType::River,
                        "M" => SquareType::Mountains,
                        "X" => SquareType::Poi,
                        _ => {
                            let town_id = ss.1.parse::<usize>().unwrap();
                            SquareType::Town(TownID(town_id))
                        }
                    };
                    regions[region_id].add_coord(Coord::new(x, y));
                    Square {
                        square_type,
                        region_id,
                    }
                })
                .collect_vec();
            map.push(parsed_row);
        }
        let n_towns = data.len() - height - 3;
        let towns = data[height + 3..]
            .iter()
            .map(|s| {
                let split_s = s.split(",").collect_vec();
                let coords = split_s[1].split_once(" ").unwrap();
                let coord = Coord {
                    x: coords.0.parse::<usize>().unwrap(),
                    y: coords.1.parse::<usize>().unwrap(),
                };
                let mut is_desired_connection = vec![false; n_towns];
                let desired_connections = split_s[2]
                    .split("-")
                    .filter(|x| *x != "")
                    .map(|x| {
                        let id = TownID(x.parse::<usize>().unwrap());
                        is_desired_connection[id.0] = true;
                        id
                    })
                    .collect_vec();
                let is_desired_connection = vec![false; n_towns];
                Town {
                    id: TownID(split_s[0].parse::<usize>().unwrap()),
                    coord,
                    desired_connections,
                    is_desired_connection,
                }
            })
            .collect_vec();

        assert_eq!(n_towns, towns.len());

        let active_connections = vec![vec![None; n_towns]; n_towns];
        let desired_connections = towns
            .iter()
            .map(|t| {
                t.desired_connections
                    .iter()
                    .map(|to| (t.id, *to))
                    .collect_vec()
            })
            .flatten()
            .collect_vec();

        Game {
            map: Map2D(map),
            regions,
            active_connections,
            enemy_tracks: Vec::new(),
            towns,
            desired_connections,
            shortest_paths: vec![vec![None; n_towns]; n_towns],
        }
    }

    #[test]
    fn large_map() {
        let path = "./data/large.txt";

        let content = lines_from_file(path);
        let mut game = init_game(content);

        game.print_map();
        game.find_shortest_paths_between_all_towns();
    }

    #[test]
    fn medium_map() {
        let path = "./data/medium.txt";

        let content = lines_from_file(path);
        let mut game = init_game(content);

        game.print_map();
        game.find_shortest_paths_between_all_towns();
    }

    #[test]
    fn small_map() {
        let path = "./data/small.txt";

        let content = lines_from_file(path);
        let mut game = init_game(content);

        game.print_map();
        game.find_shortest_paths_between_all_towns();
    }
}
