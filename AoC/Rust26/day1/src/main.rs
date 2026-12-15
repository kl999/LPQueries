use std::{collections::HashMap, fs::File, io::Read, println};

fn main() {
    let fp = "real";

    let mut file = File::options()
    .read(true)
    .open(fp)
    .unwrap();

    let mut raw = String::new();
    file.read_to_string(&mut raw).unwrap();

    let ids: Vec<_> = raw
        .replace("\r", "").split('\n')
        .map(|s| s.parse::<u32>().unwrap())
        .collect();

    let mut result: [u32; 3] = [0, 0, 0];
    let mut result2: [u32; 3] = [0, 0, 0];

    let mut hm: HashMap<u32, u32> = HashMap::new();

    for id in ids {
        *hm.entry(id).or_insert(0) += 1;
        let ct = hm[&id];

        if !result.contains(&id) {
            for i in 0..3 {
                if result[i] == 0 || hm[&result[i]] < ct {
                    result[i] = id;
                    break;
                }
            }
        }
    }

    for id in &hm {
        if !result2.contains(&id.0) {
            for i in 0..3 {
                if result2[i] == 0 || hm[&result2[i]] > *id.1 {
                    result2[i] = *id.0;
                    break;
                }
            }
        }
    }

    println!("{:?}", result);

    println!("{}", result.iter().product::<u32>());

     println!("{:?}", result2);

    println!("{}", result2.iter().product::<u32>());

    println!("End!");
}
