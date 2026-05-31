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

fn go(suffix: &[char]) -> usize {
    match suffix {
        ['"'] => 0,
        ['"', rest@..] => go(rest),
        ['\\', rest@..] => {
            match rest {
                ['\\', rest_@..] => 1 + go(rest_),
                ['"', rest_@..] => 1 + go(rest_),
                ['x', a, b, rest_@..] => {
                    if !a.is_ascii_hexdigit()
                        || !b.is_ascii_hexdigit() {
                        unreachable!("invalid hex escape: {} {}", a, b);
                    }

                    1 + go(rest_)
                }
                _ => unreachable!("invalid escape pattern: {}", suffix.iter().collect::<String>())
            }
        }
        [_, rest@..] => 1 + go(rest),
        [] => unreachable!("empty string literal")
    }
}

fn get_chars_of_string(string: &String) -> usize {
    go(
        string
            .chars()
            .collect::<Vec<_>>()
            .as_slice()
    )
}

fn solve(input: &Input) -> Output {
    input
        .iter()
        .map(|line| {
            let chars_of_string_lit = line.len();
            let chars_of_string = get_chars_of_string(line);

            chars_of_string_lit - chars_of_string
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
