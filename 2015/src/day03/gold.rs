use std::{
    env,
    process,
};
use std::io::{
    BufReader,
    Result,
    read_to_string,
};
use std::fs::File;
use std::collections::HashSet;

fn solve(input_filename: &str) -> Result<()> {
    let file = File::open(input_filename)?;
    let reader = BufReader::new(file);
    let input = read_to_string(reader);
    let mut visited = HashSet::<(i32, i32)>::new();
    visited.insert((0, 0));
    input.map(|line| {
        let it = line.trim().chars();
        let mut robo_it = it.clone();
        robo_it.next();
        let mut visit = |(curr_x, curr_y), chr| {
            let (next_x, next_y) = match chr {
                '<' => (curr_x - 1, curr_y),
                '>' => (curr_x + 1, curr_y),
                '^' => (curr_x, curr_y + 1),
                'v' => (curr_x, curr_y - 1),
                _ => unreachable!(),
            };
            visited.insert((next_x, next_y));
            (next_x, next_y)
        };
        it.step_by(2).fold((0, 0), &mut visit);
        robo_it.step_by(2).fold((0, 0), visit);
        println!("{}", visited.len());
    })
}

fn main() -> Result<()> {
    let argv = env::args().collect::<Vec<_>>();
    match argv.iter().map(&String::as_str).collect::<Vec<_>>().as_slice() {
        [_, input_filename] => {
            solve(input_filename)
        }
        [name, ..] => {
            eprintln!("usage: {} INPUT_FILE", name);
            process::exit(1);
        }
        _ => {
            unreachable!();
        }
    }
}
