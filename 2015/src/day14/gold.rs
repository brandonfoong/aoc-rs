use std::cmp::{max_by_key, min};
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::{env, process};

type Input = Vec<(String, u32, u32, u32)>;
type Output = u32;

#[allow(unused_mut)]
fn get_input(mut lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .map(|maybe_line| {
            maybe_line.map(|line| {
                let toks = line.split(' ').collect::<Vec<_>>();

                match toks.as_slice() {
                    [name, _, _, velocity, _, _, time, .., rest_time, _] => (
                        name.to_string(),
                        velocity.parse().unwrap(),
                        time.parse().unwrap(),
                        rest_time.parse().unwrap(),
                    ),
                    _ => unreachable!("unexpected input string: {}", line),
                }
            })
        })
        .collect()
}

fn solve(input: Input) -> Output {
    const TOTAL_TIME: u32 = 2503;

    let mut points_dists = vec![(0u32, 0u32); input.len()];
    for curr_time in 0..TOTAL_TIME {
        for (index, (_, velocity, time, rest_time)) in input.iter().enumerate() {
            let iteration_time = time + rest_time;
            let is_flying = (curr_time % iteration_time) < *time;
            if is_flying {
                points_dists[index].1 += velocity;
            }
        }
        let max_dist = points_dists.iter().max_by_key(|(_, dist)| dist).unwrap().1;
        for (points, dist) in points_dists.iter_mut() {
            if *dist == max_dist {
                *points += 1;
            }
        }
    }

    points_dists
        .into_iter()
        .max_by_key(|(points, _)| *points)
        .unwrap()
        .0
}

fn main() -> Result<()> {
    let argv = env::args().collect::<Vec<_>>();
    match argv
        .iter()
        .map(&String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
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
