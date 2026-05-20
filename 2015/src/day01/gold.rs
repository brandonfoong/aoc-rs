use std::{
    env,
    process,
};
use std::io::{
    BufReader,
    read_to_string,
    Result,
};
use std::fs::File;

fn solve(input_filename: &str) -> Result<()> {
    let file = File::open(input_filename)?;
    let reader = BufReader::new(file);
    let input = read_to_string(reader);
    input.map(|line| {
        let mut curr = 0;
        let pos = (|| {
            for (pos, chr) in line.trim().chars().enumerate() {
                curr = match chr {
                    '(' => curr + 1,
                    ')' => curr - 1,
                    _ => unreachable!(),
                };
                if curr == -1 {
                    return pos;
                }
            }
            panic!("santa never entered the basement");
        })();
        println!("{}", pos);
    })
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
