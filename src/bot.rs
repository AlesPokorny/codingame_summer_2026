use std::io;

macro_rules! parse_input {
    ($x:expr, $t:ident) => {
        $x.trim().parse::<$t>().unwrap()
    };
}

/**
 * Connect towns with your train tracks and disrupt the opponent's.
 **/
pub fn main() {
    let mut input_line = String::new();
    io::stdin().read_line(&mut input_line).unwrap();
    let my_id = parse_input!(input_line, i32); // 0 or 1
    let enemy_id = if my_id == 0 { 1 } else { 0 };
    let mut input_line = String::new();
    io::stdin().read_line(&mut input_line).unwrap();
    let width = parse_input!(input_line, i32); // map size
    let mut input_line = String::new();
    io::stdin().read_line(&mut input_line).unwrap();
    let height = parse_input!(input_line, i32);
    for i in 0..height as usize {
        for j in 0..width as usize {
            let mut input_line = String::new();
            io::stdin().read_line(&mut input_line).unwrap();
            let inputs = input_line.split(" ").collect::<Vec<_>>();
            let region_id = parse_input!(inputs[0], i32);
            let _type = parse_input!(inputs[1], i32); // 0 (PLAINS), 1 (RIVER), 2 (MOUNTAIN), 3 (POI)
        }
    }
    let mut input_line = String::new();
    io::stdin().read_line(&mut input_line).unwrap();
    let town_count = parse_input!(input_line, i32);
    let mut towns = vec![];

    for i in 0..town_count as usize {
        let mut input_line = String::new();
        io::stdin().read_line(&mut input_line).unwrap();
        let inputs = input_line.split(" ").collect::<Vec<_>>();
        let town_id = parse_input!(inputs[0], i32);
        let town_x = parse_input!(inputs[1], i32);
        let town_y = parse_input!(inputs[2], i32);

        let desired_connection_string = inputs[3].trim(); // comma-separated town ids e.g. 0,1,2,3
        let desired_connections: Vec<usize> = if desired_connection_string == "x" {
            vec![]
        } else {
            desired_connection_string
                .split(",")
                .map(|x| x.trim().parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
        };

        assert_eq!(
            towns.len(),
            town_id as usize,
            "You assumed the id increments. It does not."
        );
        towns.push((town_x, town_y, desired_connections));
    }

    // game loop
    loop {
        let mut input_line = String::new();
        io::stdin().read_line(&mut input_line).unwrap();
        let my_score = parse_input!(input_line, i32);
        let mut input_line = String::new();
        io::stdin().read_line(&mut input_line).unwrap();
        let foe_score = parse_input!(input_line, i32);
        let mut enemy_tracks = vec![];

        for i in 0..height as usize {
            for j in 0..width as usize {
                let mut input_line = String::new();
                io::stdin().read_line(&mut input_line).unwrap();
                let inputs = input_line.split(" ").collect::<Vec<_>>();
                let tracks_owner = parse_input!(inputs[0], i32);
                let instability = parse_input!(inputs[1], i32); // region inked (destroyed) when this >= 3.
                let inked = parse_input!(inputs[2], i32); // true if region is destroyed.

                // TODO: Use this to fill up a list of active connections to know that desired connections are fulfilled.
                let part_of_active_connections = inputs[3].trim().to_string(); // if this cell is part of one or more railway connections, this will be town ids (separated by -) in a list separated by commas. e.g. 0-1,1-2,1-3. "x" otherwise.
                if tracks_owner == enemy_id {
                    enemy_tracks.push((j, i, instability));
                }
            }
        }

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");
        let mut best = None;

        for (town_id, (town_x, town_y, desired_connections)) in towns.iter().enumerate() {
            for desired_connection in desired_connections.iter() {
                let (other_town_x, other_town_y, _) = towns[*desired_connection];
                let dist = town_x.abs_diff(other_town_x) + town_y.abs_diff(other_town_y);

                if let Some((_, _, best_distance)) = best {
                    if dist < best_distance {
                        best = Some((town_id, desired_connection, dist));
                    }
                } else {
                    best = Some((town_id, desired_connection, dist));
                }
            }
        }

        let mut best_disruption = None;

        for (x, y, instability) in enemy_tracks.iter() {
            if let Some((_, _, best_instability)) = best_disruption {
                if instability > best_instability {
                    best_disruption = Some((x, y, instability));
                }
            } else {
                best_disruption = Some((x, y, instability));
            }
        }

        // AUTOPLACE x1 y1 x2 | PLACE_TRACKS x y | DISRUPT regionId | MESSAGE text
        let (best_from, best_to, _) = best.unwrap();

        if let Some((disruption_x, disruption_y, _)) = best_disruption {
            println!(
                "AUTOPLACE {} {} {} {}; DISRUPT {} {}",
                towns[best_from].0,
                towns[best_from].1,
                towns[*best_to].0,
                towns[*best_to].1,
                disruption_x,
                disruption_y,
            )
        } else {
            println!(
                "AUTOPLACE {} {} {} {}",
                towns[best_from].0, towns[best_from].1, towns[*best_to].0, towns[*best_to].1,
            )
        }
    }
}
