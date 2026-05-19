use std::{
    env,
    process,
};
use std::io::{
    BufReader,
    Result,
    read_to_string,
};
use std::fs::File;
use md5::{
    Md5,
    Digest,
};

fn solve(input_filename: &str) -> Result<()> {
    let file = File::open(input_filename)?;
    let reader = BufReader::new(file);
    let input = read_to_string(reader);

    input.map(|line| {
        let line = line.trim();
        let mut x = 1u64;
        while (|x| {
            let mut hasher = Md5::new();
            let hash_input = format!("{}{}", line, x);
            hasher.update(hash_input);
            let output = hasher.finalize();
            match output[..3] {
                [0, 0, 0..=0xf] => return false,
                _ => {}
            }
            true
        }) (x) {
            x += 1;
        }
        println!("{}", x);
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
