use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    let fp = "real";

    let mut file = File::options().read(true).open(fp).unwrap();

    let mut raw = String::new();
    file.read_to_string(&mut raw).unwrap();

    // roygbv
    let map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)]);

    let input: Vec<i32> = raw.chars().map(|c| map[&c]).collect();

    println!("in: {:?}", input);

    let mut result= 0;
    let mut current = 0;

    for step in input.clone() {
        let mut distance = step - current;
        if distance <= 0 {distance += 6}

        result += distance;
        current = step;
    }

    println!("result: {result}");

    let mut instruction_count = HashMap::from([
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 0)]);
    
    for instruction in input {
        instruction_count
            .entry(instruction)
            .and_modify(|e| *e += 1);
    }

    result = 0;
    current = 0;

    let mut end = false;
    while !end {
        if instruction_count[&current] > 0 {
            instruction_count
            .entry(current)
            .and_modify(|e| *e -= 1);
            result += 6;
        }
        else {
            let mut lookup = current;
            loop {
                lookup -= 1;
                if lookup == current {
                    end = true;
                    break;
                } else if lookup < 0 {
                    lookup += 6;
                }

                if instruction_count[&lookup] > 0 {
                    instruction_count
                    .entry(lookup)
                    .and_modify(|e| *e -= 1);

                    let mut dist = lookup - current;
                    if dist < 0 {dist += 6}

                    result += dist;
                    current = lookup;
                    break;
                }
            }
        }
    }

    println!("result 2: {result}");

    println!("End!");
}
