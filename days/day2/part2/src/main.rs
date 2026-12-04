#![deny(clippy::pedantic)]

use std::collections::HashMap;
use std::io::Read;
use std::process::ExitCode;

use aoc_common::open_data;

fn main() -> Result<(), ExitCode> {
    let mut input_buf = open_data(2)?;
    let mut program = String::new();
    input_buf.read_to_string(&mut program).map_err(|err| {
        eprintln!("Failed to read BufReader. Message: `{err}`");
        ExitCode::from(1)
    })?;

    let order = "roygbv";
    let mut program_frequencies = program.trim().chars().fold(HashMap::new(), |mut acc, val| {
        *acc.entry(val).or_insert(0) += 1;
        acc
    });

    let mut current = 'r';
    let mut modified_program = String::new();
    loop {
        if let Some(count) = program_frequencies.remove(&current) {
            for _ in 0..count {
                modified_program.push(current);
            }
        }

        if program_frequencies.is_empty() {
            break;
        }

        current = order
            .chars()
            .rev()
            .cycle()
            .skip_while(|ch| *ch != current)
            .find(|ch| program_frequencies.contains_key(ch))
            .expect("There to still be character to find.");
    }

    eprintln!("Modified Program: `{modified_program}`");

    program = modified_program;

    let mut tape = order.chars().cycle();
    // we start on the first character, not before it.
    tape.next();
    let mut distance = 0;
    for ch in program.trim().chars() {
        for cursor_value in tape.by_ref() {
            distance += 1;
            if cursor_value == ch {
                break;
            }
        }
    }

    eprintln!("Distance: {distance}");

    Ok(())
}
