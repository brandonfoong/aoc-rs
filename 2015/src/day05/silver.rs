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

fn is_nice(line: &str) -> bool {
    let num_vowels=
        line
            .chars()
            .filter(|c| { "aeiou".contains(*c) })
            .count();
    let num_adj_repeat =
        line
            .chars()
            .zip(
                line
                    .chars()
                    .skip(1)
            )
            .filter(|(c1, c2)| { c1 == c2 })
            .count();
    const INVALID_STRINGS: [&str; 4] = ["ab", "cd", "pq", "xy"];
    let num_invalid_strings =
        INVALID_STRINGS
            .iter()
            .filter(|invalid | { line.contains(*invalid) })
            .count();

    num_vowels >= 3
        && num_adj_repeat >= 1
        && num_invalid_strings == 0
}

fn solve(input_filename: &str) -> Result<()> {
    let file = File::open(input_filename)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut num_nice = 0u64;
    while reader.read_line(&mut line)? > 0 {
        if is_nice(line.trim()) {
            num_nice += 1;
        }
        line.clear();
    }
    println!("{}", num_nice);
    Ok(())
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
