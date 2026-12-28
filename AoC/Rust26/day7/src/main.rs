use std::{
    cell::RefCell, collections::HashMap, error::Error, fmt::Debug, fs, process::ExitCode, rc::Rc,
};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let raw = fs::read_to_string("real")?
        .replace("\r", "")
        .split('\n')
        .map(|s| s.to_string())
        .collect::<Vec<_>>();

    let mut app = App::new();

    for str in raw {
        let mut split = str.split(' ');
        let name = split.next().unwrap().to_string();
        split.next();
        let s1 = split.next().unwrap();
        match s1 {
            "at" => {
                let coords = split.next().unwrap();
                let mut coords = coords.split(',');
                let x: i32 = coords.next().unwrap().parse().unwrap();
                let y: i32 = coords.next().unwrap().parse().unwrap();

                let point = At { coords: (x, y) };

                app.insert(name, Rc::new(RefCell::new(point)));
            }
            "between" => {
                let first = split.next().unwrap().to_string();
                split.next();
                let second = split.next().unwrap().to_string();

                let point = Between {
                    coords: None,
                    first,
                    second,
                };

                app.insert(name, Rc::new(RefCell::new(point)));
            }
            coords => {
                let mut coords = coords.split(',');
                let x: i32 = coords.next().unwrap().parse().unwrap();
                let y: i32 = coords.next().unwrap().parse().unwrap();
                split.next();
                let point = split.next().unwrap().to_string();

                let point_1 = From {
                    coords: None,
                    point: point.clone(),
                    x,
                    y,
                };

                app.insert(name.clone(), Rc::new(RefCell::new(point_1)));
                let complimentary = From {
                    coords: None,
                    point: name,
                    x: -x,
                    y: -y,
                };
                app.insert_add(point, Rc::new(RefCell::new(complimentary)));
            }
        }
    }

    let shovel = app.find("SHOVEL".to_string());

    println!("---2---");

    let point_x = app.find("X".to_string());

    /*for (key, point) in app.points.iter() {
        println!("{key}: {:?}", point);
    }*/

    println!("1: {:?}\n2: {:?}", shovel, point_x);

    println!("End!");
    Ok(ExitCode::SUCCESS)
}

struct App {
    points: HashMap<String, Rc<RefCell<dyn Direction>>>,
    complimentary: HashMap<String, Vec<Rc<RefCell<dyn Direction>>>>,
}
impl App {
    fn new() -> Self {
        App {
            points: HashMap::new(),
            complimentary: HashMap::new(),
        }
    }

    fn insert(&mut self, name: String, direction: Rc<RefCell<dyn Direction>>) {
        if self.points.contains_key(&name) {
            self.insert_add(name, direction);
            return;
        }
        self.points.insert(name, direction);
    }

    fn insert_add(&mut self, name: String, direction: Rc<RefCell<dyn Direction>>) {
        let vec = self.complimentary.entry(name).or_insert(Vec::new());

        vec.push(direction);
    }

    fn find(&mut self, name: String) -> Option<(i32, i32)> {
        println!("r[{name}]");

        if self.points.contains_key(&name) {
            let r = self.points[&name].clone();
            let r = r.try_borrow_mut();
            if let Ok(mut r) = r {
                let rez = r.goto(self);
                match rez {
                    Some(val) => return Some(val),
                    None => (),
                }
            } else {
                println!("cycle!");
            }
        }

        if !self.complimentary.contains_key(&name) {
            return None;
        }

        let complimentary = self.complimentary[&name]
            .iter()
            .map(|i| i.clone())
            .collect::<Vec<_>>();

        for c in complimentary {
            let c = c.try_borrow_mut();
            if let Err(_) = c {
                println!("cycle!");
                continue;
            }
            let mut c = c.unwrap();
            if let Some(result) = c.goto(self) {
                return Some(result);
            }
        }

        None
    }
}

trait Direction: Debug {
    fn goto(&mut self, app: &mut App) -> Option<(i32, i32)>;
}

#[derive(Debug)]
struct At {
    coords: (i32, i32),
}
impl Direction for At {
    fn goto(&mut self, _: &mut App) -> Option<(i32, i32)> {
        Some(self.coords)
    }
}

#[derive(Debug)]
struct From {
    coords: Option<(i32, i32)>,
    point: String,
    x: i32,
    y: i32,
}
impl Direction for From {
    fn goto(&mut self, app: &mut App) -> Option<(i32, i32)> {
        match self.coords {
            Some(coords) => Some(coords),
            None => {
                let point = app.find(self.point.clone());

                if point == None {
                    return None;
                }
                let point = point.unwrap();

                let coords = (point.0 + self.x, point.1 + self.y);

                self.coords = Some(coords);

                Some(coords)
            }
        }
    }
}

#[derive(Debug)]
struct Between {
    coords: Option<(i32, i32)>,
    first: String,
    second: String,
}

impl Direction for Between {
    fn goto(&mut self, app: &mut App) -> Option<(i32, i32)> {
        match self.coords {
            Some(coords) => Some(coords),
            None => {
                //println!("{}<--->{}", self.first, self.second);
                let first = app.find(self.first.clone());
                if first == None {
                    return None;
                }
                let first = first.unwrap();
                let second = app.find(self.second.clone());
                if second == None {
                    return None;
                }
                let second = second.unwrap();

                let diff = (second.0 - first.0, second.1 - first.1);

                let coords = (first.0 + diff.0 / 2, first.1 + diff.1 / 2);

                //println!("between: 1: {:?}, 2: {:?} => dif: {:?} = {:?}", first, second, diff, coords);

                self.coords = Some(coords);

                Some(coords)
            }
        }
    }
}
