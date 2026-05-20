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

fn solve(input_filename: &str) -> Result<()> {
    let file = File::open(input_filename)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut total_area = 0u64;
    while reader.read_line(&mut line)? > 0{
        total_area +=
            match line
                .trim()
                .split('x')
                .map(|tok| tok.parse::<u64>().expect("invalid u64 value"))
                .collect::<Vec<_>>()
                .as_slice() {
                [length, width, height] => {
                    let face_areas = [
                        length * width,
                        width * height,
                        height * length,
                    ];
                    face_areas.iter().sum::<u64>() * 2 + face_areas.iter().min().unwrap()
                },
                _ => panic!("input string has wrong format: {}", line),
            };
        line.clear();
    };
    println!("{}", total_area);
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
