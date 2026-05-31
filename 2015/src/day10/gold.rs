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

type Input = Vec<u32>;
type Output = usize;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .map(|maybe_line| {
            maybe_line.map(|line|
                line
                    .chars()
                    .map(|c| c.to_digit(10).unwrap())
                    .collect()
            )
        })
        .next()
        .unwrap()
}

fn next_look_and_say(seq: &Vec<u32>) -> Vec<u32> {
    let mut next_seq = Vec::new();
    let last_contiguous_block =
        seq
            .iter()
            .fold(None, |acc: Option<(u32, u32)>, elem| {
                if let Some((count, prev)) = acc {
                    if prev == *elem {
                        return Some((count + 1, *elem));
                    } else {
                        next_seq.push(count);
                        next_seq.push(prev);
                    }
                }

                Some((1, *elem))
            });
    if let Some((count, prev)) = last_contiguous_block {
        next_seq.push(count);
        next_seq.push(prev);
    }

    next_seq
}

fn solve(input: &Input) -> Output {
    let mut input = input.clone();
    for _ in 0..50 {
        input = next_look_and_say(&input);
    }
    input.len()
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
