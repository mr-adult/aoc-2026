#![deny(clippy::pedantic)]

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

    let mut tape = "roygbv".chars().cycle();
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
