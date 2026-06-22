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

type Input = String;
type Output = i64;

fn get_input(mut lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .next()
        .unwrap()
}

fn solve(input: Input) -> Output {
    input
        .split(|c| !"0123456789-".contains(c))
        .filter(|tok| !tok.is_empty())
        .map(|tok| tok.parse::<i64>().unwrap())
        .sum()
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
