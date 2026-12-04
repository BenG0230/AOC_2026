use std::path::Path;

use crate::read_file_strings;

pub fn find_squares() {
    let map = read_file_strings(Path::new("res/3/input"))
        .iter()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let n = map.len();

    if n != map[0].len() {
        panic!("Map not square");
    }

    let mut count = 0;

    let mut m = 1;
    while m != n {
        for i in 0..(n - m) {
            for j in 0..(n - m) {
                for k in 0..m {
                    if map[j][i + k] == '#'
                        && map[j + m - k][i] == '#'
                        && map[j + k][i + m] == '#'
                        && map[j + m][i + m - k] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
        m += 1;
    }

    println!("  {count}");
}
