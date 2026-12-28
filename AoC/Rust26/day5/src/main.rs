use std::{any::{Any, TypeId}, collections::HashSet, fs::File, io::Read, os::raw::c_void};

fn main() {
    let fp = "real";

    let mut file = File::options().read(true).open(fp).unwrap();

    let mut raw = String::new();
    file.read_to_string(&mut raw).unwrap();
    let buttons = raw
        .split(' ')
        .map(|s| s.trim_matches(['[', ']']))
        .map(|s| -> Box<dyn Op> {
            match s {
                "oct" => Box::new(Octal),
                "bksp" => Box::new(Backspace),
                s if s.len() == 1 => Box::new(AddDigit {
                    value: s.parse().unwrap(),
                }),
                s if s.chars().nth(0).unwrap() == '*' => Box::new(Multiply {
                    value: s.chars().nth(1).unwrap().to_string().parse().unwrap(),
                }),
                s if s.chars().nth(0).unwrap() == '/' => Box::new(Divide {
                    value: s.chars().nth(1).unwrap().to_string().parse().unwrap(),
                }),
                s if s.chars().nth(1).unwrap() == '-' => Box::new(Replace {
                    from: s.chars().nth(0).unwrap(),
                    value: s.chars().nth(3).unwrap(),
                }),
                _ => panic!("Unknown operation!"),
            }
        })
        .chain(vec![Box::new(Noop) as Box<dyn Op>])
        .collect::<Vec<_>>();

    let mut result = HashSet::new();
    for i1 in 0..buttons.len() {
        if (*buttons[i1]).type_id() != TypeId::of::<AddDigit>()
        && (*buttons[i1]).type_id() != TypeId::of::<Replace>() {
            continue;
        }
        for i2 in 0..buttons.len() {
            for i3 in 0..buttons.len() {
                result.insert(
                    buttons[i3].execute(
                        buttons[i2].execute(
                            buttons[i1].execute(0)))
                );
            }
        }
    }

    println!("{:?}", result);

    println!("1: {}", result.iter().sum::<i32>());

    result.clear();

    result.insert(0);

    recursive_press(&buttons, &mut result, 0);

    println!("{:?}", result);

    println!("2: {}", result.iter().sum::<i32>());

    println!("End!");
}

fn recursive_press(buttons: &[Box<dyn Op>], result: &mut HashSet<i32>, current: i32) -> () {
    for i in 0..buttons.len() {
        let value = buttons[i].execute(current);
        if value == current {continue;}
        if value > 9999 {continue;}
        if !result.insert(value) {continue;}

        recursive_press(buttons, result, value);
    }
}

trait Op: Any {
    fn execute(&self, num: i32) -> i32;
}

struct AddDigit {
    value: i32,
}
impl Op for AddDigit {
    fn execute(&self, num: i32) -> i32 {
        num * 10 + self.value
    }
}

struct Multiply {
    value: i32,
}
impl Op for Multiply {
    fn execute(&self, num: i32) -> i32 {
        num * self.value
    }
}

struct Divide {
    value: i32,
}
impl Op for Divide {
    fn execute(&self, num: i32) -> i32 {
        num / self.value
    }
}

struct Replace {
    from: char,
    value: char,
}
impl Op for Replace {
    fn execute(&self, num: i32) -> i32 {
        let s: String = num.to_string();

        s.replace(&self.from.to_string(), &self.value.to_string())
            .parse()
            .unwrap()
    }
}

struct Octal;
impl Op for Octal {
    fn execute(&self, num: i32) -> i32 {
        let mut num = num;
        let mut result = 0;
        let mut i = 0;
        loop {
            result += num % 8 * 10_i32.pow(i);
            i += 1;
            num = num / 8;
            if num == 0 {
                return result;
            }
        }
    }
}

struct Backspace;
impl Op for Backspace {
    fn execute(&self, num: i32) -> i32 {
        num / 10
    }
}

struct Noop;
impl Op for Noop {
    fn execute(&self, num: i32) -> i32 {
        num
    }
}
