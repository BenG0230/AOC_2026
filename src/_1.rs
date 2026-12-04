use std::{collections::HashMap, path::Path};

use crate::read_file_strings;

pub fn find_most_common() {
    let numbers = read_file_strings(Path::new("res/1/input"));

    let mut map: HashMap<u32, u32> = HashMap::new();

    for number in numbers {
        let number = number.parse::<u32>().unwrap();
        let mut num = *map.get(&number).unwrap_or(&0);

        num += 1;
        map.insert(number, num);
    }

    let mut temp = map.iter().collect::<Vec<_>>();
    temp.sort_unstable_by(|a, b| b.1.cmp(a.1));
    // temp.truncate(3);

    let most: u32 = temp[..3].iter().map(|(k, _v)| **k).product();
    let least: u32 = temp[(temp.len() - 3)..].iter().map(|(k, _v)| **k).product();

    println!("  {}\n  {}", most, least);
}
