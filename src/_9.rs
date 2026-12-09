use std::{collections::HashMap, path::Path};

use crate::read_file_strings;

fn parse_input(lines: &Vec<String>) -> Vec<Vec<char>> {
    lines
        .iter()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn get_open(x: usize, y: usize, map: &mut Vec<Vec<char>>) -> u8 {
    // up down left right

    let up = (y != 0 && !['#', '-', 'L', 'J'].contains(&map[y - 1][x])) as u8;
    let down = (y != map.len() - 1 && !['#', '-', 'F', '7'].contains(&map[y + 1][x])) as u8;
    let left = (x != 0 && !['#', '|', 'J', '7'].contains(&map[y][x - 1])) as u8;
    let right = (x != map[0].len() - 1 && !['#', '|', 'L', 'F'].contains(&map[y][x + 1])) as u8;
    (up << 3) | (down << 2) | (left << 1) | right
}

fn get_traces(x: usize, y: usize, map: &mut Vec<Vec<char>>) -> u8 {
    // up down left right

    let up = (y != 0 && ['|', '7', 'F'].contains(&map[y - 1][x])) as u8;
    let down = (y != map.len() - 1 && ['|', 'J', 'L'].contains(&map[y + 1][x])) as u8;
    let left = (x != 0 && ['-', 'F', 'L'].contains(&map[y][x - 1])) as u8;
    let right = (x != map[0].len() - 1 && ['-', 'J', '7'].contains(&map[y][x + 1])) as u8;
    (up << 3) | (down << 2) | (left << 1) | right
}

fn fill_map(map: &mut Vec<Vec<char>>) {
    let mut change = true;
    while change {
        change = false;
        for y in 0..map.len() {
            for x in 0..map[0].len() {
                let open = get_open(x, y, map);
                let traces = get_traces(x, y, map);

                if map[y][x] == '.' {
                    let mut c = true;
                    map[y][x] = match open {
                        0b1100 => '|',
                        0b0011 => '-',
                        0b0101 => 'F',
                        0b0110 => '7',
                        0b1001 => 'L',
                        0b1010 => 'J',
                        _ => match traces {
                            0b1100 => '|',
                            0b0011 => '-',
                            0b0101 => 'F',
                            0b0110 => '7',
                            0b1001 => 'L',
                            0b1010 => 'J',
                            _ => {
                                c = false;
                                map[y][x]
                            }
                        },
                    };
                    change |= c;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn count_print_time(map: &Vec<Vec<char>>) -> u64 {
    let print_times = HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);

    let mut time = 0;

    for y in 0..map.len() {
        for x in 0..map[0].len() {
            if map[y][x] != '.' && map[y][x] != '#' {
                let base_time = print_times.get(&map[y][x]).unwrap();
                let pos_factor = (1 + y + (x * 1000)) as u64;

                time += base_time * pos_factor;
            }
        }
    }

    time
}

fn print_map(map: &Vec<Vec<char>>) {
    println!();
    for line in map {
        let mut line_string = String::new();
        for c in line {
            line_string.push(*c);
        }
        println!("{}", line_string);
    }
}

pub fn solve() {
    let lines = read_file_strings(Path::new("res/9/test"));
    let mut map = parse_input(&lines);
    fill_map(&mut map);
    print_map(&map);
    println!("  {}", count_print_time(&map));
}
