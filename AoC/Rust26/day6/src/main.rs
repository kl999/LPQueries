use std::{cell::RefCell, collections::HashMap, error::Error, fs, process::ExitCode, rc::Rc};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let raw = fs::read_to_string("real")?
    .replace("\r", "").split('\n')
    .map(|s| s.to_string())
    .collect::<Vec<_>>();

    let mut grid = HashMap::new();

    for row in raw {
        let mut split = row.split('-');
        let id = split.next().ok_or("Empty!")?.parse::<u32>()?;
        let node = grid
            .entry(id)
            .or_insert(
                Node::new_shared(id)
            );
        let node = Rc::clone(node);

        for con in split.next().ok_or("No connections!")?
        .split(',')
        .map(|s| s.parse::<u32>()) {
            match con {
                Ok(con) => {
                    node.borrow_mut().links.push(con);
                    let links = grid
                        .entry(con)
                        .or_insert(Node::new_shared(con));
                    links.borrow_mut().links.push(id);
                },
                Err(e) => return Err(Box::new(e)),
            }
        }

        //println!("[{id}] <{:?}> {:?}", node, grid);
    }

    //println!("{:#?}", grid);

    let mut corner = 0_u32;
    for node in grid.iter() {
        if node.1.borrow().links.len() == 2 {
            corner = *node.0;
            break;
        }
    }

    //println!("corner {corner}: {:?}", grid[&corner]);

    let corner = Rc::clone(&grid[&corner]);

    let mut x0 = corner;
    let mut x1 = Rc::clone(&grid[&x0.borrow().links[0]]);
    x0.borrow_mut().bind_link(x1.borrow().id);
    x1.borrow_mut().bind_link(x0.borrow().id);
    x1.borrow_mut().x = 1;

    loop { // y
        if x0.borrow().links.len() > 1 {panic!("More than one free!")}
        if x0.borrow().links.len() == 0 {break;}

        let mut y = grid[&x0.borrow().links[0]].clone();
        x0.borrow_mut().bind_link(y.borrow().id);
        y.borrow_mut().bind_link(x0.borrow().id);
        y.borrow_mut().y = x0.borrow().y + 1;

        let y_first = y.clone();

        loop { // x
            //println!("x1: {:?}\ny: {:?}", x1, y);
            let found = x1.borrow().links.iter().filter(|i| y.borrow().links.contains(i)).next().expect("Link not found!").clone();

            let found = grid[&found].clone();

            x1.borrow_mut().bind_link(found.borrow().id);
            found.borrow_mut().bind_link(x1.borrow().id);
            y.borrow_mut().bind_link(found.borrow().id);
            found.borrow_mut().bind_link(y.borrow().id);

            found.borrow_mut().y = y.borrow().y;
            found.borrow_mut().x = y.borrow().x + 1;
            y = found;
            x0 = x1;
            let expected_x = x0.borrow().x + 1;

            let is_x1_found = x0.borrow()
            .bound.iter()
            .filter(|i| grid[i].borrow().x == expected_x)
            .map(|i| i.clone())
            .collect::<Vec<_>>();
            match is_x1_found.iter().next() {
                Some(found_id) => x1 = grid[found_id].clone(),
                None => {
                    if x0.borrow().links.len() == 0 {break;}
                    x1 = grid[&x0.borrow().links[0]].clone();
                    x0.borrow_mut().bind_link(x1.borrow().id);
                    x1.borrow_mut().bind_link(x0.borrow().id);
                    x1.borrow_mut().x = expected_x;
                }
            }
        }

        x0 = y_first;
        x1 = grid[x0.borrow().bound.iter().filter(|i| grid[i].borrow().x == 1).next().expect("Should exist!")].clone();
    }

    for (_, node) in grid.iter() {
        let node = node.borrow();
        //println!("{} ({}, {}) l: {:?} b: {:?}", node.id, node.x, node.y, node.links, node.bound)
    }

    let mut max_x = 0;
    let mut max_y = 0;
    for (_, node) in grid.iter() {
        let node = node.borrow();
        if max_x < node.x {max_x = node.x}
        if max_y < node.y {max_y = node.y}
    }
    let width = max_x + 1;
    let height = max_y + 1;

    println!("h: {height}\nw: {width}");

    let mid_x = width / 2;
    let mid_y = height / 2;

    for (_, node) in grid.iter() {
        let node = node.borrow();
        if node.x == mid_x && node.y == mid_y{
            println!("center = {}", node.id)
        }
    }

    let real = [
        grid[&1].clone(),
        grid[&2].clone(),
        grid[&3].clone()
    ];

    let ideal = [
        (47,30),
        (29,59),
        (56,35)
    ];

    println!("{:?}", real.iter().map(|i| (i.borrow().x, i.borrow().y)).collect::<Vec<_>>());
    println!("{:?}", ideal);

    let cy = grid[&2026].clone();
    println!("2026: ({}, {})", cy.borrow().x, cy.borrow().y);

    let mut flip_x = false;
    let mut flip_y = false;

    for i in 0..real.len() {
        if real[i].borrow().x != ideal[i].0 {
            flip_x = true;
        }
        if real[i].borrow().y != ideal[i].1 {
            flip_y = true;
        }
    }

    let mut rez_x = cy.borrow().x;
    let mut rez_y = cy.borrow().y;
    if flip_x {rez_x = width - rez_x - 1}
    if flip_y {rez_y = height - rez_y - 1}
    println!("{rez_x},{rez_y}");

    println!("End!");
    Ok(ExitCode::SUCCESS)
}

#[derive(Debug)]
struct Node {
    id: u32,
    x: u32,
    y: u32,
    links: Vec<u32>,
    bound: Vec<u32>,
}

impl Node {
    fn new(id: u32) -> Self {
        Node {
            id,
            x: 0,
            y: 0,
            links: Vec::new(),
            bound: Vec::new(),
        }
    }

    fn new_shared(id: u32) -> Rc<RefCell<Node>> {
        Rc::new(RefCell::new(
            Self::new(id)
        ))
    }

    fn bind_link(&mut self, id: u32) {
        self.links.retain(|i| *i != id);
        self.bound.push(id);
    }
}
