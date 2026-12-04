use std::{fs, path::Path, time::Instant};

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
    let s = Instant::now();
    println!("1:");
    _1::find_most_common();
    println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);

    let s = Instant::now();
    println!("\n2:");
    _2::find_dist();
    println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);

    let s = Instant::now();
    println!("\n3:");
    _3::find_squares();
    println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);

    let s = Instant::now();
    println!("\n4:");
    _4::find_code();
    _4::find_large_code();
    println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
}
