use std::{fs, path::Path, time::Instant};

mod _1;
mod _2;
mod _3;
mod _4;
mod _5;
mod _6;
mod _7;
mod _8;
mod _9;

pub fn read_file_strings(path: &Path) -> Vec<String> {
    match fs::read_to_string(path) {
        Ok(contents) => contents.lines().map(String::from).collect(),
        Err(e) => panic!("{}", e),
    }
}

fn main() {
    // println!("1:");
    // let s = Instant::now();
    // _1::find_most_common();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n2:");
    // let s = Instant::now();
    // _2::find_dist();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n3:");
    // let s = Instant::now();
    // _3::find_squares();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n4:");
    // let s = Instant::now();
    // _4::find_code();
    // _4::find_large_code();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n5:");
    // let s = Instant::now();
    // _5::generate_numbers();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n6:");
    // let s = Instant::now();
    // _6::solve();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n7:");
    // let s = Instant::now();
    // _7::find_shovel();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
    //
    // println!("\n8:");
    // let s = Instant::now();
    // _8::find_password();
    // println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);

    println!("\n9:");
    let s = Instant::now();
    _9::solve();
    println!("{}ms", s.elapsed().as_micros() as f32 / 1000.0);
}
