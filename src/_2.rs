use std::path::Path;

use crate::read_file_strings;

// part 1 (and 2)
pub fn find_dist() {
    let programs = read_file_strings(Path::new("res/2/input"));
    let waypoints = "roygbv";

    for program in programs {
        let program = sort_program(program);

        let mut program = program.chars().peekable();

        let mut curr_pos = 0;
        let mut next_waypoint = program.next();

        while let Some(waypoint) = next_waypoint {
            curr_pos += 1;
            if waypoints.chars().nth(curr_pos % waypoints.len()).unwrap() == waypoint {
                next_waypoint = program.next();
            }
        }

        println!("  {curr_pos}");
    }
}

// part 2
pub fn sort_program(program: String) -> String {
    let mut chars = program.chars().collect::<Vec<_>>();
    chars.sort_by_key(|c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => i32::MAX,
    });
    chars.iter().collect::<String>()
}
