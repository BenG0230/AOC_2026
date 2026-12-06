use std::path::Path;

use crate::read_file_strings;

fn apply_button(button: &str, current_val: String) -> String {
    let button = &button[1..button.len() - 1];
    let mut new_val = current_val.clone();

    if button.len() == 1 {
        if current_val == "0" {
            new_val = button.to_string();
        } else {
            new_val.push_str(button);
        }
    } else if button.chars().next().unwrap() == '*' {
        let val = button[1..].parse::<i32>().unwrap();
        new_val = (current_val.parse::<i32>().unwrap() * val).to_string();
    } else if button.chars().next().unwrap() == '/' {
        let val = button[1..].parse::<i32>().unwrap();
        new_val = (current_val.parse::<i32>().unwrap() / val).to_string();
    } else if button.chars().nth(1).unwrap() == '-' {
        let vals = button.split("->").collect::<Vec<_>>();
        new_val = new_val.replace(vals[0], vals[1]);
    } else if button == "oct" {
        let val = current_val.parse::<i32>().unwrap();
        new_val = format!("{:o}", val);
    } else if button == "bksp" {
        new_val = new_val[..new_val.len() - 1].to_string();
    } else {
        // Nothing button
    }

    if new_val.len() == 0 {
        new_val = String::from("0");
    }

    // println!("{new_val}");
    new_val
}

fn apply_all_buttons(val: String, button_strings: &Vec<&str>) -> Vec<String> {
    let mut results = Vec::new();
    for button in button_strings {
        let new_val = apply_button(button, val.clone());

        if new_val.len() <= 4 {
            results.push(new_val);
        }
    }

    results
}

pub fn generate_numbers() {
    let lines = read_file_strings(Path::new("res/5/input"));
    let button_strings = lines[0].split_whitespace().collect::<Vec<_>>();

    let mut visited: Vec<i32> = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    stack.push(String::from("0"));

    while !stack.is_empty() {
        let current = stack.pop().unwrap();

        for new in apply_all_buttons(current, &button_strings) {
            if !visited.contains(&new.parse::<i32>().unwrap()) {
                visited.push(new.parse::<i32>().unwrap());
                stack.push(new);
            }
        }
    }

    println!("  {:?}", visited.iter().sum::<i32>());
}
