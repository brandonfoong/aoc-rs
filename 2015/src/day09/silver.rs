use aoc_rs::StaticBitmap;
use std::cmp::{max, min};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::{env, process};

type Input = Vec<Vec<u32>>;
type Output = u32;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    let mut adjacency_matrix: Vec<Vec<u32>> = Vec::new();
    let mut location_to_index: HashMap<String, usize> = HashMap::new();

    lines
        .map(|maybe_line| {
            maybe_line.map(|line| {
                let toks = line.split(' ').collect::<Vec<_>>();
                match toks.as_slice() {
                    [src, "to", dest, "=", dist] => {
                        let dist_val = dist.parse::<u32>().unwrap();
                        let next_index = location_to_index.len();
                        let src_index = *location_to_index
                            .entry(src.to_string())
                            .or_insert(next_index);
                        let next_index = location_to_index.len();
                        let dest_index = *location_to_index
                            .entry(dest.to_string())
                            .or_insert(next_index);
                        let max_index = max(src_index, dest_index);
                        adjacency_matrix
                            .resize_with(max(adjacency_matrix.len(), max_index + 1), || Vec::new());
                        let resize_at_least = |v: &mut Vec<u32>, size: usize, value: u32| {
                            let vsize = v.len();
                            v.resize(max(vsize, size), value);
                        };
                        resize_at_least(&mut adjacency_matrix[src_index], max_index + 1, 0);
                        resize_at_least(&mut adjacency_matrix[dest_index], max_index + 1, 0);
                        adjacency_matrix[src_index][dest_index] = dist_val;
                        adjacency_matrix[dest_index][src_index] = dist_val;
                    }
                    _ => unreachable!("invalid input string: {}", line),
                }
            })
        })
        .collect::<Result<()>>()
        .map(|_| adjacency_matrix)
}

fn solve(input: &Input) -> Output {
    let num_locations = input.len();
    let num_bitmasks = 2usize.pow(num_locations as u32);
    let visited_all = num_bitmasks - 1;
    let mut dp_table: Vec<Vec<Option<u32>>> =
        vec![vec![None; num_bitmasks as usize]; num_locations];
    for visited_bitmap in (1..num_bitmasks).map(|visited| StaticBitmap::new(visited as u64)) {
        match visited_bitmap.bits.count_ones() {
            1 => {
                let index = visited_bitmap.into_iter().next().unwrap() as usize;
                dp_table[index][visited_bitmap.bits as usize] = Some(0)
            }
            _ => {
                for dest in visited_bitmap.into_iter() {
                    let visited_before_dest = (|| {
                        let mut visited_copy = visited_bitmap.clone();
                        visited_copy.unset(dest);

                        visited_copy
                    })();
                    for src in visited_before_dest.into_iter() {
                        let dist = dp_table[src as usize][visited_before_dest.bits as usize]
                            .map(|d| d + input[src as usize][dest as usize]);
                        let current_min_dist =
                            dp_table[dest as usize][visited_bitmap.bits as usize];
                        // monoidal operations, hooray!
                        dp_table[dest as usize][visited_bitmap.bits as usize] = current_min_dist
                            .and_then(|min_dist| dist.map(|d| min(min_dist, d)))
                            .or(current_min_dist)
                            .or(dist);
                    }
                }
            }
        }
    }

    (0..num_locations)
        .map(|location| dp_table[location][visited_all].unwrap())
        .min()
        .unwrap()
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
