use std::{error::Error, fs, process::ExitCode, result};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let raw = fs::read_to_string("real")?
        .replace("\r", "")
        .split('\n')
        .map(|s| s.to_string())
        .collect::<Vec<_>>();

    let seed = raw[0].split(' ').take(2).last().ok_or("No seed!")?.to_string();
    let from: usize = raw[1].split(' ').take(3).last().ok_or("No from!")?.parse()?;
    let length: usize = raw[2].split(' ').take(3).last().ok_or("No length!")?.parse()?;

    let result1 = get_password_2(&seed, from, length);

    println!("1: {result1}");

    let result2 = get_password_2(&seed, (from as usize) + 100_000_000_000_000, length);

    println!("2: {result2}");

    println!("End!");

    Ok(ExitCode::SUCCESS)
}

fn _get_password(seed: &String, from: usize, length: usize) -> String {
    let total = from + length;

    let mut expand = seed.clone();

    for i in 0.. {
        let add = &expand[i..(i + i + 1)];
        let add = (add.chars().into_iter().rev()).fold(String::new(), |acc, i| acc + &i.to_string());
        expand = expand + &add;

        if expand.len() >= total {
            break;
        }
    }

    println!("{expand}");

    expand[(from - 1)..(from + length - 1)].to_string()
}

fn get_password_2(seed: &String, from: usize, length: usize) -> String {
    let mut real: Vec<u8> = seed.bytes().collect();

    let mut real_ptr = 0;
    let mut result_length = seed.len();

    let mut i = 0;
    loop {
        let prev_length = result_length;
        result_length += i + 1;
        if real.len() < i + i + 1 {
            loop {
                let mut add: Vec<u8> = real[real_ptr..(real_ptr + real_ptr + 1)]
                    .iter()
                    .rev()
                    .map(|i| *i)
                    .collect();

                real.append(&mut add);

                real_ptr += 1;

                if real.len() >= i + i + 1 {
                    break;
                }
            }

            //println!("{}", String::from_utf8_lossy_owned(real.iter().map(|i|*i).collect()));
        }
        if result_length > from + length {
            let prev: Vec<u8> = real[(i-1)..(i-1 + i-1 + 1)].iter()
                .rev()
                .map(|i| *i)
                .collect();
            let cur: Vec<u8> = real[i..(i + i + 1)].iter()
                .rev()
                .map(|i| *i)
                .collect();
            let two_last = [prev, cur].concat();

            //let x = (i + 1 - 1) - (prev_length - (from - 1));
            let x = from - prev_length + i - 1;

            //println!("2 last: {}\n{x}", String::from_utf8_lossy_owned(two_last.iter().map(|i|*i).collect()));

            let result: Vec<u8> = two_last[x..(x+length)].iter()
                .map(|i| *i)
                .collect();

            return String::from_utf8_lossy_owned(result);
        }
        i += 1;
    }
}
