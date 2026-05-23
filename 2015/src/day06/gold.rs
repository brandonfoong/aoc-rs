use std::{
    env,
    process,
};
use std::io::{
    BufRead,
    BufReader,
    Result,
};
use std::fs::File;
use std::cmp::{
    max,
    min,
};
use std::collections::BTreeSet;

enum Action {
    TurnOn,
    TurnOff,
    Toggle,
}

#[derive(Clone, Copy)]
struct Coord {
    x: u32,
    y: u32,
}

type Input = Vec<(Action, Coord, Coord)>;
type Output = u32;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .map(|maybe_line| {
            maybe_line.map(|line| {
                let toks = line.split(' ').collect::<Vec<_>>();
                let action  =
                    match toks.as_slice() {
                        ["turn", "on", ..] => Action::TurnOn,
                        ["turn", "off", ..] => Action::TurnOff,
                        ["toggle", ..] => Action::Toggle,
                        _ => { unreachable!("invalid action: {}", line); }
                    };
                let coords =
                    match toks.as_slice() {
                        [.., a, "through", b] => {
                            let parse_coords = |coord_str: &str| {
                                match coord_str.split(',').collect::<Vec<_>>().as_slice() {
                                    [x, y] => {
                                        return Coord {
                                            x: x.parse::<u32>().unwrap(),
                                            y: y.parse::<u32>().unwrap(),
                                        }
                                    }
                                    _ => {
                                        unreachable!("invalid coord string: {}", coord_str);
                                    }
                                };
                            };

                            (parse_coords(a), parse_coords(b))
                        }
                        _ => { unreachable!("invalid line: {}", line); }
                    };

                (action, coords.0, coords.1)
            })
        })
    .collect()
}

fn get_unique_coords(container: &Input, proj: impl Fn(Coord) -> u32) -> BTreeSet<u32> {
    container
        .iter()
        .flat_map(|(_, c1, c2)| -> [Coord; 2] { [ *c1, *c2] })
        .map(proj)
        .collect()
}

fn get_compressed_coord_ranges(container: &Input, proj: impl Fn(Coord) -> u32) -> Vec<(u32, u32)> {
    get_unique_coords(container, proj)
        .iter()
        .scan(None, |st: &mut Option<u32>, elem| {
            // TODO: there's gotta be a better way to do this
            // than performing an allocation each time...
            let ranges: Vec<_> = match st {
                None => vec![ (*elem, *elem) ],
                Some(prev) => vec![ (*prev + 1, *elem - 1), (*elem, *elem) ],
            };
            *st = Some(*elem);

            Some(ranges)
        })
        .flatten()
        .collect()
}

fn solve(input: Input) -> Output {
    let xs = get_compressed_coord_ranges(&input, |c| c.x);
    let ys = get_compressed_coord_ranges(&input, |c| c.y);
    let get_x_index = |x| {
        if let Ok(index) = xs.binary_search(&(x, x)) {
            return index;
        }
        unreachable!("ranges should contain {}", x);
    };
    let get_y_index = |y| {
        if let Ok(index) = ys.binary_search(&(y, y)) {
            return index;
        }
        unreachable!("ranges should contain {}", y);
    };
    let mut grid = vec![vec![0u32; ys.len()]; xs.len()];
    input
        .iter()
        .for_each(|(action, c1, c2)| {
            let x1 = get_x_index(c1.x);
            let x2 = get_x_index(c2.x);
            let y1 = get_y_index(c1.y);
            let y2 = get_y_index(c2.y);
            for x in min(x1, x2)..=max(x1, x2) {
                for y in min(y1, y2)..=max(y1, y2) {
                    match action {
                        Action::TurnOn => grid[x][y] += 1,
                        Action::TurnOff => grid[x][y] = grid[x][y].saturating_sub(1),
                        Action::Toggle => grid[x][y] += 2,
                    }
                }
            }
        });

    grid
        .into_iter()
        .zip(xs)
        .fold(0u32, |acc, (grid_y, x_range)| {
            let x_range_length = x_range.1 - x_range.0 + 1;

            grid_y
                .into_iter()
                .zip(&ys)
                .fold(acc, |acc2, (is_set, y_range)| {
                    let y_range_length = y_range.1 - y_range.0 + 1;

                    acc2 + x_range_length * y_range_length * is_set
                })
        })
}

fn main() -> Result<()> {
    let argv = env::args().collect::<Vec<_>>();
    match argv.iter().map(&String::as_str).collect::<Vec<_>>().as_slice() {
        [_, input_filename] => {
            let file = File::open(input_filename)?;
            let reader = BufReader::new(file);
            let input = get_input(reader.lines())?;
            let output = solve(input);
            println!("{}", output);
        }
        [name, ..] => {
            eprintln!("usage: {} INPUT_FILE", name);
            process::exit(1);
        }
        _ => {
            unreachable!();
        }
    }

    Ok(())
}
