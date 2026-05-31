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
use std::cmp::{
    max,
    min,
};
use std::collections::HashMap;

type Input = Vec<Vec<u32>>;
type Output = u32;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    let mut adjacency_matrix: Vec<Vec<u32>> = Vec::new();
    let mut location_to_index: HashMap<String, usize> = HashMap::new();

    lines
        .map(|maybe_line| {
            maybe_line
                .map(|line| {
                    let toks =
                        line
                            .split(' ')
                            .collect::<Vec<_>>();
                    match toks.as_slice() {
                        [src, "to", dest, "=", dist] => {
                            let dist_val =
                                dist
                                    .parse::<u32>()
                                    .unwrap();
                            let next_index = location_to_index.len();
                            let src_index =
                                *location_to_index
                                    .entry(src.to_string())
                                    .or_insert(next_index);
                            let next_index = location_to_index.len();
                            let dest_index =
                                *location_to_index
                                    .entry(dest.to_string())
                                    .or_insert(next_index);
                            let max_index = max(src_index, dest_index);
                            adjacency_matrix
                                .resize_with(max(adjacency_matrix.len(), max_index + 1), || Vec::new() );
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
    let mut dp_table: Vec<Vec<Option<u32>>> = vec![vec![None; num_bitmasks as usize]; num_locations];
    for visited in 1..num_bitmasks {
        match visited.count_ones() {
            1 => dp_table[visited.trailing_zeros() as usize][visited as usize] = Some(0),
            _ => {
                let mut bitmask_ = visited;
                while bitmask_ > 0 {
                    let mut min_dist: Option<u32> = None;
                    let dest = bitmask_.trailing_zeros();
                    let dest_bitmask = 2usize.pow(dest);
                    let visited_before_dest = visited & !dest_bitmask;
                    let mut bitmask__ = visited_before_dest;
                    while bitmask__ > 0 {
                        let src = bitmask__.trailing_zeros();
                        if let Some(_) = min_dist {
                            min_dist = min_dist
                                .map(|dist|
                                    min(
                                        dist,
                                        dp_table[src as usize][visited_before_dest].unwrap()
                                            + input[src as usize][dest as usize]
                                    )
                                );
                        } else {
                            min_dist = Some(
                                dp_table[src as usize][visited_before_dest].unwrap()
                                    + input[src as usize][dest as usize]
                            );
                        }
                        
                        bitmask__ &= bitmask__ - 1;
                    }
                    dp_table[dest as usize][visited] = min_dist;

                    bitmask_ &= bitmask_ - 1;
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
