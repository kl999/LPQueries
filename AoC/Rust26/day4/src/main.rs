use std::{fs::File, io::Read};

fn main() {
    let fp = "real";

    let mut file = File::options().read(true).open(fp).unwrap();

    let mut raw = String::new();
    file.read_to_string(&mut raw).unwrap();

    let input = raw
        .replace("\r", "").split('\n')
        .map(|s| s.to_string())
        .collect::<Vec<_>>();

    let mut result: u32 = 0;

    for row in input {
        let t = min_length(&row);

        println!("{row}: {t}");

        result += t;
    }

    println!("1: {result}");

    let input = raw
    .replace("\r", "")
    .replace("\n", "");

    println!("2: {}", min_length(&input));

    println!("End!");
}

fn min_length(row: &String) -> u32 {
    let full = row.trim_matches('?');

    if full.len() == 0 {
        return 1;
    }

    for len in 1..(full.len() + 1) {
        if spits(full.chars().collect(), len) {
            return len as u32;
        }
    }

    panic!("Unreachable!")
}

fn spits(mut full: Vec<char>, len: usize) -> bool {
    if len == full.len() {return true}

    let parts = full.len() / len + 1;

    for i in 0..len {
        for p in 1..parts {
            if i + len * p >= full.len() {
                break;
            }

            if full[i] == '?'
            && full[i + len * p] != '?' {
                full[i] = full[i + len * p];
            }

            if full[i + len * p] != '?'
            && full[i] != full[i + len * p] {
                return false
            }
        }
    }

    true
}
