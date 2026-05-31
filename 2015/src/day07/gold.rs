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
use std::collections::HashMap;

enum GateInput {
    And(String, String),
    Or(String, String),
    Lshift(String, u8),
    Rshift(String, u8),
    Not(String),
    Const(u16),
    Equals(String),
}
type Gate = String;
type GateOutput = Gate;

type Input = HashMap<GateOutput, GateInput>;
type Output = u16;

fn get_input(lines: impl Iterator<Item = Result<String>>) -> Result<Input> {
    lines
        .map(|maybe_line| {
            maybe_line.map(|line| {
                let toks = line.split(' ').collect::<Vec<_>>();

                match toks.as_slice() {
                    [.., "->", gate_output] => {
                        let gate_input =
                            match toks.as_slice() {
                                [x, "AND", y, ..] => GateInput::And(x.to_string(), y.to_string()),
                                [x, "OR", y, ..] => GateInput::Or(x.to_string(), y.to_string()),
                                [x, "LSHIFT", c, ..] => GateInput::Lshift(x.to_string(), c.parse().unwrap()),
                                [x, "RSHIFT", c, ..] => GateInput::Rshift(x.to_string(), c.parse().unwrap()),
                                ["NOT", x, ..] => GateInput::Not(x.to_string()),
                                [x, ..] => {
                                    if x.chars().all(char::is_numeric) {
                                        GateInput::Const(x.parse().unwrap())
                                    } else {
                                        GateInput::Equals(x.to_string())
                                    }
                                }
                                _ => unreachable!("invalid gate inputs: {}", line),
                            };

                        return (gate_output.to_string(), gate_input);
                    }
                    _ => unreachable!("invalid gate output: {}", line),
                }
            })
        })
        .collect::<Result<HashMap<_, _>>>()
        .map(|mut input| {
            // ugly hack. there are lines like "1 AND ab -> cd"
            // we should support an Input enum which is either
            // a gate or a constant, but i'm too lazy to support
            // that for now
            // so we just hardcode a "1" gate that carries the
            // value 1
            input.extend([("1".to_string(), GateInput::Const(1))]);

            input
        })
}

fn solve_(input: &Input) -> Output {
    let mut num_dependencies = HashMap::<&Gate, u32>::new();
    let mut dependees = HashMap::<&Gate, Vec<&Gate>>::new();
    for (gate_output, gate_inputs) in input {
        match gate_inputs {
            GateInput::And(x, y)
                | GateInput::Or(x, y) => {
                    num_dependencies.insert(gate_output, 2);
                    dependees
                        .entry(x)
                        .or_insert(Vec::new())
                        .push(gate_output);
                    dependees
                        .entry(y)
                        .or_insert(Vec::new())
                        .push(gate_output);
                }
            GateInput::Lshift(x, _)
                | GateInput::Rshift(x, _)
                | GateInput::Not(x)
                | GateInput::Equals(x) => {
                    num_dependencies.insert(gate_output, 1);
                    dependees
                        .entry(x)
                        .or_insert(Vec::new())
                        .push(gate_output);
                }
            GateInput::Const(_) => {
                num_dependencies.insert(gate_output, 0);
            }
        };
    }
    let mut evaluated_gates = HashMap::<&str, u16>::new();
    let mut to_process =
        num_dependencies
            .iter()
            .filter(|(_, v)| **v == 0)
            .map(|(k, _)| *k)
            .collect::<Vec<_>>();
    while let Some(gate) = to_process.pop() {
        match &input[gate] {
            GateInput::And(x, y) => {
                evaluated_gates
                    .insert(
                        gate,
                        evaluated_gates[&x[..]] & evaluated_gates[&y[..]]);
            }
            GateInput::Or(x, y) => {
                evaluated_gates
                    .insert(
                        gate,
                        evaluated_gates[&x[..]] | evaluated_gates[&y[..]]);
            }
            GateInput::Lshift(x, c) => {
                evaluated_gates.insert(gate, evaluated_gates[&x[..]] << c);
            }
            GateInput::Rshift(x, c) => {
                evaluated_gates.insert(gate, evaluated_gates[&x[..]] >> c);
            }
            GateInput::Not(x) => {
                evaluated_gates.insert(gate, !evaluated_gates[&x[..]]);
            }
            GateInput::Const(c) => { evaluated_gates.insert(gate, *c); }
            GateInput::Equals(x) => {
                evaluated_gates.insert(gate, evaluated_gates[&x[..]]);
            }
        };
        if let Some(deps) = dependees.get(gate) {
            for dep in deps.iter() {
                let remaining_dependencies =
                    num_dependencies
                        .get_mut(dep)
                        .unwrap();
                *remaining_dependencies -= 1;
                if *remaining_dependencies == 0 {
                    to_process.push(dep);
                }
            }
        }
    }

    evaluated_gates["a"]
}

fn solve(input: &mut Input) -> Output {
    let silver = solve_(input);
    // yuck. i suppose the "correct" way to go about
    // this might be to create a "shadow" circuit
    // with gates x' for each gate x in the original
    // circuit, mapping a -> b', and finding the value
    // of gate a'
    if let Some(b_input) = input.get_mut("b") {
        *b_input = GateInput::Const(silver);
    }

    solve_(input)
}

fn main() -> Result<()> {
    let argv = env::args().collect::<Vec<_>>();
    match argv.iter().map(&String::as_str).collect::<Vec<_>>().as_slice() {
        [_, input_filename] => {
            let file = File::open(input_filename)?;
            let reader = BufReader::new(file);
            let mut input = get_input(reader.lines())?;
            let output = solve(&mut input);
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
