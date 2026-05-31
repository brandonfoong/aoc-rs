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
use std::collections::HashSet;

type Input = Vec<char>;
type Output = String;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .map(|maybe_line| {
            maybe_line.map(|line|
                line
                    .chars()
                    .collect()
            )
        })
        .next()
        .unwrap()
}

fn is_valid_password(password: &Vec<char>) -> bool {
    let has_increasing_straight =
        password
            .windows(3)
            .any(|window|
                match window {
                    [a, b, c] => *a as u8 + 1 == *b as u8 && *b as u8 + 1 == *c as u8,
                    _ => unreachable!("should only have windows of size 3"),
                });
    let has_invalid_characters =
        password
            .iter()
            .any(|c| "iol".contains(*c));
    let num_non_overlapping_pairs =
        password
            .windows(2)
            .filter(|window|
                match window {
                    [a, b] => a == b,
                    _ => unreachable!("should only have windows of size 2"),
                })
            .collect::<HashSet<_>>()
            .len();

    has_increasing_straight
        && !has_invalid_characters
        && num_non_overlapping_pairs >= 2
}

fn next_password(curr: &Vec<char>) -> Vec<char> {
    let mut carry = true;
    let mut next: Vec<char> = Vec::new();
    for chr in curr.iter().rev() {
        let next_chr =
            match (chr, carry) {
                ('z', true) => 'a',
                (_, true) => {
                    carry = false;
                    (*chr as u8 + 1) as char
                }
                (_, false) => *chr,
            };
        next.push(next_chr);
    }
    if carry {
        next.push('a');
    }

    next
        .into_iter()
        .rev()
        .collect()
}

fn solve(input: &Input) -> Output {
    let mut candidate = next_password(input);
    while !is_valid_password(&candidate) {
        candidate = next_password(&candidate);
    }
    candidate = next_password(&candidate);
    while !is_valid_password(&candidate) {
        candidate = next_password(&candidate);
    }

    candidate
        .iter()
        .collect()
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
