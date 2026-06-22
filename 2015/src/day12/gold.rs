use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alphanumeric0, i64 as nom_i64};
use nom::multi::separated_list0;
use nom::sequence::{delimited, separated_pair};
use nom::{IResult, Parser};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::{env, process};

type Input = Json;
type Output = i64;

enum Json {
    Array(Vec<Json>),
    Object(HashMap<String, Json>),
    Number(i64),
    String(String),
}

// Roughly, the (simplified) JSON grammar
//
// JSON   := '[' ']'
//         | '[' JSON (',' JSON)* ']'
//         | '{' '}'
//         | '{' KV (',' KV)* '}'
//         | NUM
//         | STRING
//
// STRING := '"' TEXT '"'
//
// KV     := STRING ':' JSON
//
// NUM    := -?[0-9]+

fn parse_array(input: &str) -> IResult<&str, Json> {
    delimited(tag("["), separated_list0(tag(","), parse_json), tag("]"))
        .map(Json::Array)
        .parse(input)
}

fn parse_object(input: &str) -> IResult<&str, Json> {
    delimited(
        tag("{"),
        separated_list0(
            tag(","),
            separated_pair(
                delimited(tag("\""), alphanumeric0, tag("\"")).map(&str::to_string),
                tag(":"),
                parse_json,
            ),
        ),
        tag("}"),
    )
    .map(|kvs| kvs.into_iter().collect::<HashMap<_, _>>())
    .map(Json::Object)
    .parse(input)
}

fn parse_number(input: &str) -> IResult<&str, Json> {
    nom_i64.map(Json::Number).parse(input)
}

fn parse_string(input: &str) -> IResult<&str, Json> {
    delimited(tag("\""), alphanumeric0, tag("\""))
        .map(&str::to_string)
        .map(Json::String)
        .parse(input)
}

fn parse_json(input: &str) -> IResult<&str, Json> {
    alt((parse_array, parse_object, parse_number, parse_string)).parse(input)
}

fn get_input(mut lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines.next().unwrap().map(|line| {
        let json_str = line.chars().collect::<String>();
        let (suffix, json) = parse_json(json_str.as_str()).unwrap();
        assert_eq!(suffix, "", "non-empty suffix: {}", suffix);

        json
    })
}

fn sum_non_red(json: &Json) -> Output {
    match json {
        Json::Array(vec) => vec.iter().map(sum_non_red).sum(),
        Json::Object(hashmap) => {
            let has_red_property = hashmap
                .iter()
                .filter(|(_, val)| match val {
                    Json::String(string) => string == "red",
                    _ => false,
                })
                .count()
                > 0;

            if has_red_property {
                0
            } else {
                hashmap
                    .iter()
                    .map(|(key, val)| if key == "red" { 0 } else { sum_non_red(val) })
                    .sum()
            }
        }

        Json::Number(val) => *val,
        Json::String(_) => 0,
    }
}

fn solve(input: Input) -> Output {
    sum_non_red(&input)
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
