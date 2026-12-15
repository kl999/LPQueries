use std::{fs::File, io::Read};

fn main() {
    let fp = "real";

    let mut file = File::options().read(true).open(fp).unwrap();

    let mut raw = String::new();
    file.read_to_string(&mut raw).unwrap();

    let input: Box<dyn IsCharAtCoord> = Box::new(raw
        .replace("\r", "")
        .split('\n')
        .map(|s| s.chars().collect())
        .collect::<Vec<Vec<char>>>());

    
    let (height, width) = input.get_sides();

    let mut result = 0;
    for y in 0..(height - 1) {
    for x in 0..(width - 1) {
        result += input.squares_at_coord(x, y);
    }}

    println!("result: {result}");

    println!("End!");
}

trait IsCharAtCoord {
    fn is_char_at_coord(&self, x: i32, y: i32, ch: char) -> bool;
    fn get_sides(&self) -> (usize, usize);
    fn squares_at_coord(&self, x: usize, y: usize) -> i32;
}

impl IsCharAtCoord for Vec<Vec<char>> {
    fn is_char_at_coord(&self, x: i32, y: i32, ch: char) -> bool {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) {
            if y < self.len() && x < self[y].len() {
                return self[y][x] == ch;
            }
            return false;
        }
        else {false}
    }
    
    fn get_sides(&self) -> (usize, usize) {
        if self.len() == 0 {
            return (0,0);
        }

        if self[0].len() == 0 {
            return (0,0);
        }

        (self.len(), self[0].len())
    }
    
    fn squares_at_coord(&self, x: usize, y: usize) -> i32 {
        if !self.is_char_at_coord(x as i32, y as i32, '#') {
            return 0;
        }

        let mut result = 0;
        let (_, width) = self.get_sides();

        for i in (x + 1)..width {
            let dist: usize = i - x;

            /*println!("x: {x}, y: {y}, d: {dist}, ul: {}, ll: {}, lr: {}",
                self.is_char_at_coord(i as i32, y as i32, '#'),
                self.is_char_at_coord(i as i32,
                    (y  + dist) as i32, '#'),
                    self.is_char_at_coord(x as i32, (y  + dist) as i32, '#'));*/

            if self.is_char_at_coord(i as i32, y as i32, '#')
                && self.is_char_at_coord(i as i32, (y  + dist) as i32, '#')
                && self.is_char_at_coord(x as i32, (y  + dist) as i32, '#') {
                result += 1;
            }
        }

        result
    }
}
