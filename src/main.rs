use std::{fs, path::Path};

mod _1;
mod _2;
mod _3;
mod _4;

pub fn read_file_strings(path: &Path) -> Vec<String> {
    match fs::read_to_string(path) {
        Ok(contents) => contents.lines().map(String::from).collect(),
        Err(e) => panic!("{}", e),
    }
}

fn main() {
    // _1::find_most_common();
    // _2::find_dist();
    // _3::find_squares();
    _4::find_code();
    _4::find_large_code();
}
