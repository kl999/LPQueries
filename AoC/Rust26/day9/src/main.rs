use std::{cell::RefCell, collections::VecDeque, error::Error, fs, process::ExitCode};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let raw = fs::read_to_string("real")?
        .replace("\r", "")
        .split('\n')
        .map(|s| s.to_string())
        .collect::<Vec<_>>();

    let height = raw.len();
    if height <= 0 {
        return Err("Empty file!".into());
    }
    let width = raw.iter().next().unwrap().chars().count();
    if width <= 0 {
        return Err("No width!".into());
    }

    let grid = Grid::new(height, width);

    map_initial(raw, height, width, &grid)?;

    place_imminent_all(&grid)?;

    //grid.show();

    let result1 = count_cost(&grid)?;

    println!("1: {result1}");

    //grid.show();

    if let Some(grid) = search_path_outer(&grid)? {
        let result2 = count_cost(&grid)?;
        println!("2: {result2}");

        grid.show();
    }
    else {
        println!("2: No path!");
    }

    println!("End!");
    Ok(ExitCode::SUCCESS)
}

fn search_path_outer(grid: &Grid) -> Result<Option<Grid>, Box<dyn Error>> {
    let start = grid.cell_at((0, 0)).expect("Start should exist!");

    if !start.borrow().defined {
        return Err("Top left not defined!".into());
    }

    let current: (usize, usize) = (0, 0);
    let previous = start.borrow().bound[1];

    let (current, previous) = walk_defined(grid, current, previous);

    if let Some(result) = search_path(grid, current, previous, 0)? {
        return Ok(Some(result));
    }

    Ok(None)
}

fn search_path(grid: &Grid, current: (usize, usize), previous: (usize, usize), stack_depth: usize) -> Result<Option<Grid>, Box<dyn Error>> {
    //grid.show_with_pos(current); println!("********************************************");
    //print!("[{stack_depth}]");

    let cell = grid.cell_at(current.convert()).expect("Free cell should exist!");

    if cell.borrow().bound.len() == 2 {
        let next = *cell.borrow().bound.iter()
            .filter(|i| **i != previous)
            .next().expect("Should be 2-nd bound");

        if define_cell(grid, cell, next).is_err() {
            return Ok(None);
        }

        let (next, previous) = walk_defined(grid, next, current);

        if next == (0, 0) {
            let free_left = grid.check_if_free_left();
            if free_left {
                return Ok(None);
            } else {
                return Ok(Some(grid.clone()));
            }
        }

        return search_path(grid, next, previous, stack_depth + 1);
    }

    let free = cell.borrow().free.clone();

    for next_coords in free {
        let copy_grid = grid.clone();
        let cell = copy_grid.cell_at(current.convert()).expect("Free cell should exist!");

        if define_cell(&copy_grid, cell, next_coords).is_err() {
            continue;
        }

        /*let next = copy_grid.cell_at(next_coords.convert()).expect("Next cell should exist!");

        if next.borrow().defined {
            let (next, previous) = walk_defined(&copy_grid, next_coords, current);
            if next_coords == (0, 0) {
                if copy_grid.check_if_free_left() {
                    continue;
                } else {
                    return Ok(Some(copy_grid));
                }
            }
            if let Some(grid) = search_path(&copy_grid, next, previous, stack_depth + 1)? {
                return Ok(Some(grid));
            }
            continue;
        }*/

        if let Some(grid) = search_path(&copy_grid, next_coords, current, stack_depth + 1)? {
            return Ok(Some(grid));
        } else {
            continue;
        }
    }

    Ok(None)
}

fn define_cell(grid: &Grid, cell: &RefCell<Cell>, next_coords: (usize, usize)) -> Result<(), Box<dyn Error>> {
    let con = grid
    .cell_at(next_coords.convert())
    .ok_or("Should exist con")?;

    bind(cell, con);

    let free = cell.borrow().free.clone();
    for con in free {
        let con = grid
            .cell_at((con.0 as i32, con.1 as i32))
            .ok_or("Should exist con")?;

        unbind(cell, con);
    }

    let center = cell.borrow().coords;

    let (one, two) = {
        let cell = cell.borrow();
        let mut iter = cell.bound.iter();
        (
            sub_coords(center, *iter.next().unwrap()),
            sub_coords(center, *iter.next().unwrap()),
        )
    };

    let symbol = match add_coords(one, two) {
        (0, 0) => {
            if one.0 != 0 {
                '-'
            } else {
                '|'
            }
        }
        (-1, -1) => 'J',
        (-1, 1) => '7',
        (1, 1) => 'F',
        (1, -1) => 'L',
        _ => return Err("Unknown point diff!".into()),
    };

    cell.borrow_mut().symbol = symbol;
    cell.borrow_mut().defined = true;

    // Can lead to cycles!
    // F--7
    // L--J
    /*let mut check = VecDeque::new();
    if center.0 > 0 { check.push_back((center.0.strict_sub(1), center.1)); }
    if center.1 > 0 { check.push_back((center.0, center.1.strict_sub(1))); }
    check.push_back((center.0 + 1, center.1));
    check.push_back((center.0, center.1 + 1));
    place_imminent(grid, &mut check)?;*/

    Ok(())
}

fn walk_defined(grid: &Grid, current: (usize, usize), previous: (usize, usize)) -> ((usize, usize), (usize, usize)) {
    let mut previous = previous;
    let mut current = current;

    loop {
        let cell = grid.cell_at(current.convert()).expect("Cell should exist!");
        if !cell.borrow().defined {
            return (current, previous);
        }
        let next = *cell.borrow().bound.iter()
            .filter(|i| **i != previous)
            .next().expect("Should be 2-nd bound");

        if next == (0, 0) {
            return (next, current);
        }

        (previous, current) = (current, next);
    }
}

fn count_cost(grid: &Grid) -> Result<i64, Box<dyn Error>> {
    let mut result = 0;

    for y in 0..grid.height {
    for x in 0..grid.width {
        let cost = match grid.symbol_at((x, y)) {
            '.' => continue,
            '#' => continue,
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            symbol => return Err(format!("Unknown symbol {symbol}").into())
        };

        result += cost * (1 + y + x * 1000) as i64
    }}

    Ok(result)
}

fn place_imminent_all(grid: &Grid) -> Result<(), Box<dyn Error>> {
    let mut check = VecDeque::new();
    for cell in grid.cells.iter() {
        if !cell.borrow().defined {
            check.push_back(cell.borrow().coords);
        }
    }

    place_imminent(grid, &mut check)?;

    Ok(())
}

fn place_imminent(grid: &Grid, check: &mut VecDeque<(usize, usize)>) -> Result<(), Box<dyn Error>> {
    loop {
        if check.len() == 0 {
            break;
        }

        //println!("{:?}", check);

        let (x, y) = check.pop_front().unwrap();
        let cell = grid.cell_at((x as i32, y as i32));
        if !cell.is_some() {
            continue;
        }
        let cell = cell.unwrap();

        if cell.borrow().defined {
            continue;
        }

        //println!("{:?}", cell.borrow());

        let cons = cell.borrow().bound.len() + cell.borrow().free.len();
        if cons > 2 {
            if cell.borrow().bound.len() != 2 {
                continue;
            }

            let free = cell.borrow().free.clone();
            for con in free {
                let con = grid
                    .cell_at((con.0 as i32, con.1 as i32))
                    .ok_or("Should exist con")?;

                unbind(cell, con);
            }
        } else if cons < 2 {
            return Err(format!("Not enough connections {:?}", cell.borrow().coords).into());
        } else if cons == 2 {
            let items = cell.borrow().free.clone();
            for con in items {
                let con = grid
                    .cell_at((con.0 as i32, con.1 as i32))
                    .ok_or("Should exist con")?;

                if con.borrow().defined {continue;}

                bind(cell, con);
            }
        }

        let center = cell.borrow().coords;

        let (one, two) = {
            let cell = cell.borrow();
            let mut iter = cell.bound.iter();
            (
                sub_coords(center, *iter.next().unwrap()),
                sub_coords(center, *iter.next().unwrap()),
            )
        };

        let symbol = match add_coords(one, two) {
            (0, 0) => {
                if one.0 != 0 {
                    '-'
                } else {
                    '|'
                }
            }
            (-1, -1) => 'J',
            (-1, 1) => '7',
            (1, 1) => 'F',
            (1, -1) => 'L',
            _ => return Err("Unknown point diff!".into()),
        };

        cell.borrow_mut().symbol = symbol;
        cell.borrow_mut().defined = true;

        if center.0 > 0 { check.push_back((center.0.strict_sub(1), center.1)); }
        if center.1 > 0 { check.push_back((center.0, center.1.strict_sub(1))); }
        check.push_back((center.0 + 1, center.1));
        check.push_back((center.0, center.1 + 1));
    }

    Ok(())
}

fn sub_coords(center: (usize, usize), point: (usize, usize)) -> (i32, i32) {
    (
        point.0 as i32 - center.0 as i32,
        point.1 as i32 - center.1 as i32,
    )
}

fn add_coords(one: (i32, i32), two: (i32, i32)) -> (i32, i32) {
    (
        one.0 as i32 + two.0 as i32,
        one.1 as i32 + two.1 as i32,
    )
}

fn map_initial(
    raw: Vec<String>,
    height: usize,
    width: usize,
    grid: &Grid,
) -> Result<(), Box<dyn Error>> {
    let mut raw = raw.into_iter();
    Ok(for y in 0..height {
        let row = raw.next().ok_or("Get row!")?;
        let mut row = row.chars();
        for x in 0..width {
            let c = row.next().ok_or("Width inconsistent!")?;

            let cell = grid.cell_at((x as i32, y as i32)).ok_or("Should exist!")?;
            let left = grid.cell_at((x as i32 - 1, y as i32));
            let top = grid.cell_at((x as i32, y as i32 - 1));

            cell.borrow_mut().symbol = c;
            match c {
                '.' => {
                    if let Some(left) = left {
                        let symbol = left.borrow().symbol;
                        match symbol {
                            '.' => set_free(left, cell),
                            'F' => bind(left, cell),
                            'L' => bind(left, cell),
                            '-' => bind(left, cell),
                            _ => (),
                        }
                    }
                    if let Some(top) = top {
                        let symbol = top.borrow().symbol;
                        match symbol {
                            '.' => set_free(top, cell),
                            'F' => bind(top, cell),
                            '7' => bind(top, cell),
                            '|' => bind(top, cell),
                            _ => (),
                        }
                    }
                }
                'F' => {
                    cell.borrow_mut().defined = true;
                }
                '7' => {
                    cell.borrow_mut().defined = true;
                    bind(left.expect("7 to invalid!"), cell);
                }
                'L' => {
                    cell.borrow_mut().defined = true;
                    bind(top.expect("L to invalid!"), cell);
                }
                'J' => {
                    cell.borrow_mut().defined = true;
                    bind(left.expect("J to left invalid!"), cell);
                    bind(top.expect("J to top invalid!"), cell);
                }
                '#' => {
                    cell.borrow_mut().defined = true;
                }
                '-' => {
                    cell.borrow_mut().defined = true;
                    bind(left.expect("- to invalid!"), cell);
                }
                '|' => {
                    cell.borrow_mut().defined = true;
                    bind(top.expect("| to invalid!"), cell);
                }
                _ => return Err("Unknown symbol".into()),
            }
        }
    })
}

fn bind(one: &RefCell<Cell>, two: &RefCell<Cell>) {
    let r_coords = one.borrow().coords;
    let l_coords = two.borrow().coords;

    two.borrow_mut().bound.push(r_coords);
    one.borrow_mut().bound.push(l_coords);

    two.borrow_mut().free.retain(|i| *i != r_coords);
    one.borrow_mut().free.retain(|i| *i != l_coords);
}

fn set_free(left: &RefCell<Cell>, cell: &RefCell<Cell>) {
    left.borrow_mut().free.push(cell.borrow().coords);
    cell.borrow_mut().free.push(left.borrow().coords);
}

fn unbind(one: &RefCell<Cell>, two: &RefCell<Cell>) {
    let r_coords = one.borrow().coords;
    let l_coords = two.borrow().coords;

    two.borrow_mut().free.retain(|i| *i != r_coords);
    one.borrow_mut().free.retain(|i| *i != l_coords);
}

#[derive(Debug, Clone)]
struct Cell {
    symbol: char,
    coords: (usize, usize),
    defined: bool,
    free: Vec<(usize, usize)>,
    bound: Vec<(usize, usize)>,
}

#[derive(Clone)]
struct Grid {
    cells: Vec<RefCell<Cell>>,
    height: usize,
    width: usize,
}

impl Grid {
    fn new(height: usize, width: usize) -> Self {
        let mut cells = Vec::with_capacity(height * width);

        for y in 0..height {
            for x in 0..width {
                cells.push(RefCell::new(Cell {
                    symbol: '?',
                    coords: (x, y),
                    defined: false,
                    free: Vec::new(),
                    bound: Vec::new(),
                }));
            }
        }

        Grid {
            cells,
            height,
            width,
        }
    }

    fn cell_at(&self, coords: (i32, i32)) -> Option<&RefCell<Cell>> {
        let (x, y) = coords;
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }

        let index = y * (self.width as i32) + x;

        Some(&self.cells[index as usize])
    }

    fn show(&self) {
        for y in 0..self.height {
            let row = self.cells[y * self.width..(y + 1) * self.width]
                .iter()
                .fold(String::new(), |acc, i| acc + &i.borrow().symbol.to_string());

            println!("{row}");
        }
    }
    
    #[allow(dead_code)]
    fn show_with_pos(&self, current: (usize, usize)) {
        for y in 0..self.height {
            let mut row = self.cells[y * self.width..(y + 1) * self.width]
                .iter()
                .fold(String::new(), |acc, i| acc + &i.borrow().symbol.to_string());

            if y == current.1 {
                row.replace_range(current.0..(current.0+1), "o");
            }

            println!("{row}");
        }
    }
    
    fn symbol_at(&self, coords: (usize, usize)) -> char {
        let (x, y) = coords;
        let index = y * self.width + x;

        self.cells[index].borrow().symbol
    }

    fn check_if_free_left(&self) -> bool {
        //println!("check_if_free_left");
        
        for cell in self.cells.iter() {
            if !cell.borrow().defined {
                return true;
            }
        }

        false
    }
}

trait Convert<T> {
    fn convert(self) -> T;
}

impl Convert<(usize, usize)> for (i32, i32) {
    fn convert(self) -> (usize, usize) {
        if self.0 < 0 || self.1 < 0 {
            return (0, 0);
        }
        (self.0 as usize, self.1 as usize)
    }
}

impl Convert<(i32, i32)> for (usize, usize) {
    fn convert(self) -> (i32, i32) {
        (self.0 as i32, self.1 as i32)
    }
}

impl Convert<(i64, i64)> for (usize, usize) {
    fn convert(self) -> (i64, i64) {
        (self.0 as i64, self.1 as i64)
    }
}
