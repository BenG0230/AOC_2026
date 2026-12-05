use std::path::Path;

use crate::read_file_strings;

pub fn find_large_code() {
    let barcode = read_file_strings(Path::new("res/4/input")).join("");

    for k in 1..=barcode.len() {
        let code = &barcode[..k];
        let works = test_code(&barcode, code);

        if works {
            println!("  {k}");
            break;
        }
    }
}

pub fn find_code() {
    let barcodes = read_file_strings(Path::new("res/4/test"));
    let mut total = 0;

    for barcode in barcodes {
        for k in 1..=barcode.len() {
            let code = &barcode[..k];
            let works = test_code(&barcode, code);

            if works {
                total += k;
                break;
            }
        }
    }

    println!("  {total}");
}

fn test_code(barcode: &str, code: &str) -> bool {
    let mut code = String::from(code);
    for i in 0..barcode.len() {
        let c = barcode.chars().nth(i).unwrap();

        if c == '?' {
            continue;
        }

        let j = i % code.len();

        let code_c = code.chars().nth(j).unwrap();
        if code_c == '?' {
            code.replace_range(j..=j, &c.to_string());
        } else if code_c != c {
            return false;
        }
    }

    true
}
