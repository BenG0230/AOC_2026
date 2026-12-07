use std::{collections::HashMap, path::Path};

use crate::read_file_strings;

#[derive(Debug, Copy, Clone)]
enum Location<'a> {
    Pos(i32, i32),
    From(&'a str, i32, i32),
    Between(&'a str, &'a str),
    Away(&'a str, &'a str),
}

fn parse_coords(coords: &str) -> (i32, i32) {
    let coord = coords.split(',').collect::<Vec<_>>();
    (coord[0].parse().unwrap(), coord[1].parse().unwrap())
}

fn parse_input<'a>(lines: &'a Vec<String>) -> HashMap<&'a str, Location<'a>> {
    let mut locations: HashMap<&str, Location> = HashMap::new();

    let mut things_to_check = Vec::new();

    for line in lines {
        let mut parts = line.split_whitespace();
        let item = parts.next().unwrap();

        parts.next();

        match parts.next() {
            Some("at") => {
                let pos = parts.next().unwrap();
                let pos = parse_coords(pos);

                locations.insert(item, Location::Pos(pos.0, pos.1));
            }
            Some("between") => {
                let other1 = parts.next().unwrap();
                parts.next();
                let other2 = parts.next().unwrap();

                if locations.contains_key(item) {
                    things_to_check.push((item, Location::Between(other1, other2)));
                } else {
                    locations.insert(item, Location::Between(other1, other2));
                }
            }
            Some(pos) => {
                let distance = parse_coords(pos);
                parts.next();
                let other = parts.next().unwrap();

                if !locations.contains_key(other) {
                    things_to_check.push((item, Location::From(other, distance.0, distance.1)));
                }

                locations.insert(item, Location::From(other, distance.0, distance.1));
            }
            _ => {}
        }
    }

    loop {
        let mut change = false;
        let mut num_removed = 0;

        let temp = things_to_check.clone();
        for (i, thing) in temp.iter().enumerate() {
            let item = thing.0;
            match thing.1 {
                Location::Between(a, b) => {}
                Location::From(a, dx, dy) => {}
                _ => unreachable!(),
            }
        }

        if !change {
            break;
        }
    }

    locations
}

fn find_item<'a>(item: &'a str, locations: &HashMap<&'a str, Location<'a>>) -> (i32, i32) {
    print!("{item}");
    let loc = locations.get(item);
    println!("->{:?}", loc);
    match loc {
        Some(loc) => match loc {
            Location::Pos(x, y) => return (*x, *y),
            Location::From(a, x, y) => {
                let other_loc = find_item(a, locations);

                return (other_loc.0 + x, other_loc.1 + y);
            }
            Location::Between(a, b) => {
                let a_loc = find_item(a, locations);
                let b_loc = find_item(b, locations);

                return ((a_loc.0 + b_loc.0) / 2, (a_loc.1 + b_loc.1) / 2);
            }
            Location::Away(a, b) => {
                let a_loc = find_item(a, locations);
                let b_loc = find_item(b, locations);

                return (
                    b_loc.0 + (a_loc.0 - b_loc.0) * 2,
                    b_loc.1 + (a_loc.1 - b_loc.1) * 2,
                );
            }
        },
        _ => return (1, 1),
    }
}

pub fn find_shovel() {
    let lines = read_file_strings(Path::new("res/7/input"));
    let mut locations = parse_input(&lines);

    let shovel = find_item("SHOVEL", &locations);
    let x = find_item("X", &locations);

    println!("  {:?}", shovel);
    println!("  {:?}", x);
}
