use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader};
use std::process::ExitCode;

fn main() -> Result<(), ExitCode> {
    let input = OpenOptions::new()
        .read(true)
        .write(false)
        .open("./days/day1/data.txt")
        .map_err(|err| {
            eprintln!("Failed to read data. Message: `{err}`");
            ExitCode::from(1)
        })?;

    let buf_reader = BufReader::new(input);
    let mut values = Vec::new();
    for line in buf_reader.lines() {
        let line = line.map_err(|err| {
            eprintln!("Failed to read line. Message: `{err}`");
            ExitCode::from(1)
        })?;

        let trimmed = line.trim();
        let int_value = trimmed.parse::<i32>().map_err(|err| {
            eprintln!("Failed to parse `{trimmed}` as an integer. Message: `{err}`");
            ExitCode::from(1)
        })?;

        values.push(int_value);
    }

    let mut frequencies = HashMap::new();
    for value in values {
        *frequencies.entry(value).or_insert(0) += 1;
    }

    let mut value_frequencies = frequencies.into_iter().collect::<Vec<_>>();
    value_frequencies.sort_by_key(|key_value| key_value.1);

    let mut product_pt1 = 1;
    for value in value_frequencies.iter().rev().take(3) {
        product_pt1 *= value.0;
    }

    let mut product_pt2 = 1;
    for value in value_frequencies.iter().take(3) {
        product_pt2 *= value.0;
    }
    
    eprintln!("Part 1 answer: {product_pt1}");
    eprintln!("Part 2 answer: {product_pt2}");

    Ok(())
}
