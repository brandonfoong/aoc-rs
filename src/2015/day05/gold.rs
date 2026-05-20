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

fn is_nice(line: &str) -> bool {
    let mut char_pairs = HashSet::new();
    let mut has_non_overlapping_pair = false;
    let line_chars =
        line
            .chars()
            .collect::<Vec::<_>>();
    line_chars
        .windows(2)
        .fold(None, |prev_pair, window| {
            if char_pairs.contains(window) {
                has_non_overlapping_pair = true;
            }
            if let Some(val) = prev_pair {
                char_pairs.insert(val);
            }
            Some(window)
        });
    let has_repeating_with_one_between = line_chars
        .windows(3)
        .fold(false, |acc, window| {
            match window {
                [x, _, y] if x == y => {
                    return true;
                }

                _ => {}
            }
            acc
        });

    has_non_overlapping_pair && has_repeating_with_one_between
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
