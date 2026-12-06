use std::{
    collections::{HashMap, VecDeque},
    path::Path,
};

use crate::read_file_strings;

fn find_connections<'a>(lines: &'a Vec<String>) -> HashMap<&'a str, Vec<&'a str>> {
    let mut map: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in lines {
        let mut split = line.split('-');
        let parent = split.next().unwrap();
        let values = split.next().unwrap().split(',').collect::<Vec<_>>();

        for value in values {
            let mut parent_current = map.get_mut(parent).cloned().unwrap_or_default();
            let mut value_current = map.get_mut(value).cloned().unwrap_or_default();

            if !parent_current.contains(&value) {
                parent_current.push(value);
                value_current.push(parent);
            }

            map.insert(parent, parent_current);
            map.insert(value, value_current);
        }
    }
    map
}

fn get_corners<'a>(map: &HashMap<&'a str, Vec<&str>>) -> [&'a str; 4] {
    let mut corners = [""; 4];
    let mut i = 0;
    for (key, value) in map {
        if value.len() == 2 {
            corners[i] = key;
            i += 1;
        }
    }
    corners
}

fn find_distances_from<'a>(
    source: &'a str,
    map: &'a HashMap<&'a str, Vec<&str>>,
) -> HashMap<&'a str, u32> {
    let mut distances: HashMap<&str, u32> = HashMap::new();
    distances.insert(source, 0);

    let mut q = VecDeque::new();
    q.push_back(source);

    while !q.is_empty() {
        let curr = q.pop_front().unwrap();

        for neighbour in map.get(curr).unwrap() {
            if let None = distances.get(neighbour) {
                distances.insert(neighbour, distances.get(curr).unwrap() + 1);
                q.push_back(neighbour);
            }
        }
    }
    distances
}

pub fn solve() {
    let lines = read_file_strings(Path::new("res/6/input"));
    let map = find_connections(&lines);
    let corners = get_corners(&map);

    let corner_a = corners[rand::random_range(0..4)];
    let distance_a = find_distances_from(corner_a, &map);

    let mut corner_b = "";
    for corner in corners {
        if corner != corner_a {
            if corner_b != "" {
                if distance_a.get(corner).unwrap() < distance_a.get(corner_b).unwrap() {
                    corner_b = corner;
                }
            } else {
                corner_b = corner;
            }
        }
    }
    let distance_b = find_distances_from(corner_b, &map);

    let n = *distance_a.get(corner_b).unwrap() as usize;
    let mut grid = vec![vec![""; n + 1]; n + 1];

    populate_grid(&mut grid, &distance_a, &distance_b);
    println!("  {}", grid[n / 2][n / 2]);

    // This code sucks
    let want_1 = (47, 30);
    let want_2 = (29, 59);
    let want_3 = (56, 35);

    let mut a = find_n(&grid, "1");
    let mut b = find_n(&grid, "2");
    let mut c = find_n(&grid, "3");

    let mut n = 0;
    loop {
        while (a.0 - b.0 != want_1.0 - want_2.0
            || a.1 - b.1 != want_1.1 - want_2.1
            || a.0 - c.0 != want_1.0 - want_3.0
            || a.1 - c.1 != want_1.1 - want_3.1
            || b.0 - c.0 != want_2.0 - want_3.0
            || b.1 - c.1 != want_2.1 - want_3.1)
            && n < 4
        {
            grid = rotate_grid(&grid);
            a = find_n(&grid, "1");
            b = find_n(&grid, "2");
            c = find_n(&grid, "3");

            n += 1
        }

        if n != 4 {
            break;
        } else {
            for row in grid.iter_mut() {
                row.reverse();
            }
            n = 0;
        }
    }
    let wanted = find_n(&grid, "2026");

    let actual = (wanted.0 + (want_1.0 - a.0), wanted.1 + (want_1.1 - a.1));
    println!("  {:?}", actual);
}

fn find_n(grid: &Vec<Vec<&str>>, n: &str) -> (i32, i32) {
    for y in 0..grid.len() {
        for x in 0..grid.len() {
            if grid[y][x] == n {
                return (y as i32, x as i32);
            }
        }
    }
    (0, 0)
}

fn populate_grid<'a>(
    grid: &mut Vec<Vec<&'a str>>,
    distance_a: &HashMap<&'a str, u32>,
    distance_b: &HashMap<&'a str, u32>,
) {
    for key in distance_a.keys() {
        let dist_a = distance_a.get(key).unwrap();
        let dist_b = distance_b.get(key).unwrap();

        let y = ((dist_a + dist_b) as usize - (grid.len() - 1)) / 2;
        let x = *dist_a as usize - y;
        grid[y][x] = key;
    }
}

fn rotate_grid<'a>(grid: &Vec<Vec<&'a str>>) -> Vec<Vec<&'a str>> {
    let n = grid.len();
    let mut rotated = vec![vec![""; n]; n];

    for y in 0..n {
        for x in 0..n {
            rotated[x][y] = grid[y][x];
        }
    }

    for row in rotated.iter_mut() {
        row.reverse()
    }
    rotated
}

fn print_grid(grid: &Vec<Vec<&str>>) {
    for line in grid {
        println!("{:?}", line);
    }
}
