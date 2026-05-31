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

type Input = Vec<String>;
type Output = usize;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .collect()
}

fn solve(input: &Input) -> Output {
    input
        .iter()
        .map(|line| {
            let chars_of_string_lit = line.len();
            let chars_of_encoded_string =
                2 +
                    line
                        .chars()
                        .map(|chr| {
                            match chr {
                                '"' => 2,
                                '\\' => 2,
                                _ => 1,
                            }
                        })
                        .sum::<usize>();

            chars_of_encoded_string - chars_of_string_lit
        })
        .sum()
}

fn main() -> Result<()> {
    let argv = env::args().collect::<Vec<_>>();
    match argv.iter().map(&String::as_str).collect::<Vec<_>>().as_slice() {
        [_, input_filename] => {
            let file = File::open(input_filename)?;
            let reader = BufReader::new(file);
            let input = get_input(reader.lines())?;
            let output = solve(&input);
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
