use std::cmp::max;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::{env, process};

type Input = Vec<Vec<i32>>;
type Output = i32;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    let mut adjacency_matrix: Vec<Vec<i32>> = Vec::new();
    let mut person_to_index: HashMap<String, usize> = HashMap::new();
    let mut index_of_person = |name: &str| {
        let next_index = person_to_index.len();

        if let Some(index) = person_to_index.get(name) {
            return *index;
        } else {
            person_to_index.insert(name.to_string(), next_index);
            return next_index;
        }
    };
    let resize_at_least = |v: &mut Vec<i32>, size: usize, value: i32| {
        let vsize = v.len();
        v.resize(max(vsize, size), value);
    };

    lines
        .map(|maybe_line| {
            maybe_line.map(|line| {
                let toks = line
                    .split([' ', '.'])
                    .filter(|tok| !tok.is_empty())
                    .collect::<Vec<_>>();
                match toks.as_slice() {
                    [
                        a,
                        "would",
                        gain_lose,
                        x,
                        "happiness",
                        "units",
                        "by",
                        "sitting",
                        "next",
                        "to",
                        b,
                    ] => {
                        let a_index = index_of_person(a);
                        let b_index = index_of_person(b);
                        let x_val = x.parse::<i32>().unwrap()
                            * match *gain_lose {
                                "gain" => 1,
                                "lose" => -1,
                                _ => {
                                    unreachable!("invalid line: {}", line);
                                }
                            };
                        let max_index = max(a_index, b_index);
                        adjacency_matrix
                            .resize_with(max(adjacency_matrix.len(), max_index + 1), || Vec::new());
                        resize_at_least(&mut adjacency_matrix[a_index], max_index + 1, 0);
                        resize_at_least(&mut adjacency_matrix[b_index], max_index + 1, 0);
                        adjacency_matrix[a_index][b_index] = x_val;
                    }
                    _ => unreachable!("invalid input string: {}", line),
                }
            })
        })
        .collect::<Result<()>>()
        .map(|_| {
            for row in adjacency_matrix.iter_mut() {
                row.push(0);
            }
            adjacency_matrix.push(vec![0; adjacency_matrix.len() + 1]);

            adjacency_matrix
        })
}

fn solve(input: &Input) -> Output {
    // start with initial person input.len() - 1 so we exclude them
    let num_indexes = input.len() - 1;
    let initial_index = input.len() - 1;
    let num_bitmasks = 2usize.pow(num_indexes as u32);
    let visited_all = num_bitmasks - 1;
    let mut dp_table: Vec<Vec<Option<i32>>> = vec![vec![None; num_bitmasks as usize]; num_indexes];
    for visited in 1..num_bitmasks {
        match visited.count_ones() {
            1 => {
                let index = visited.trailing_zeros() as usize;
                dp_table[index][visited as usize] =
                    Some(input[index][num_indexes] + input[num_indexes][index]);
            }
            _ => {
                let mut bitmask_ = visited;
                while bitmask_ > 0 {
                    let mut max_happiness: Option<i32> = None;
                    let dest = bitmask_.trailing_zeros();
                    let dest_bitmask = 2usize.pow(dest);
                    let visited_before_dest = visited & !dest_bitmask;
                    let mut bitmask__ = visited_before_dest;
                    while bitmask__ > 0 {
                        let src = bitmask__.trailing_zeros();
                        if let Some(_) = max_happiness {
                            max_happiness = max_happiness.map(|happiness| {
                                max(
                                    happiness,
                                    dp_table[src as usize][visited_before_dest].unwrap()
                                        + input[src as usize][dest as usize]
                                        + input[dest as usize][src as usize],
                                )
                            });
                        } else {
                            max_happiness = Some(
                                dp_table[src as usize][visited_before_dest].unwrap()
                                    + input[src as usize][dest as usize]
                                    + input[dest as usize][src as usize],
                            );
                        }

                        bitmask__ &= bitmask__ - 1;
                    }
                    dp_table[dest as usize][visited] = max_happiness;

                    bitmask_ &= bitmask_ - 1;
                }
            }
        }
    }

    (0..num_indexes)
        .map(|index| {
            dp_table[index][visited_all].unwrap()
                + input[index][initial_index]
                + input[initial_index][index]
        })
        .max()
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
