use std::path::Path;

use crate::read_file_strings;

fn parse_input(lines: &Vec<String>) -> (String, usize, usize) {
    let parts = lines
        .iter()
        .map(|l| l.split(' ').collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let seed = parts[0][1].to_string();
    let start = parts[1][2].parse::<usize>().unwrap();
    let length = parts[2][2].parse::<usize>().unwrap();

    (seed, start, length)
}

fn find_n_character(n: usize, seed: &String) -> char {
    if n < seed.len() {
        return seed.chars().nth(n).unwrap();
    }

    let o = n - seed.len();

    let t = (((1.0 + 8.0 * (o as f64)).sqrt() - 1.0) / 2.0).floor() as usize;

    let k = (t * (t + 1)) / 2;
    return find_n_character((2 * t) - (n - (seed.len() + k)), seed);
}

pub fn find_password() {
    // pass the password to the pass warden to pass the pass password challenge
    let lines = read_file_strings(Path::new("res/8/input"));
    let (seed, mut start, length) = parse_input(&lines);

    let mut pass1 = String::new();
    let mut pass2 = String::new();
    for i in (start - 1)..(start - 1 + length) {
        pass1.push(find_n_character(i, &seed));
    }
    start += 100000000000000;
    for i in (start - 1)..(start - 1 + length) {
        pass2.push(find_n_character(i, &seed));
    }

    println!("  {}", pass1);
    println!("  {}", pass2);
}
