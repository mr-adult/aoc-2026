#![deny(clippy::pedantic)]

use std::io::BufRead;
use std::process::ExitCode;

use aoc_common::open_data;

fn main() -> Result<(), ExitCode> {
    let input = open_data(3)?;
    let grid = input
        .lines()
        .map(|line| {
            let line = line.map_err(|err| {
                eprintln!("Failed to read line. Message: `{err}`");
                ExitCode::from(1)
            })?;

            line.trim()
                .chars()
                .map(|ch| match ch {
                    '#' => Ok(Some(())),
                    '.' => Ok(None),
                    other => {
                        eprintln!("Failed to parse. Found character `{other}`");
                        Err(ExitCode::from(1))
                    }
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut num_squares = 0;
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col].is_none() {
                continue;
            }

            for square_size in 1..(grid.len() - row).min(grid[row].len() - col) {
                if grid[row + square_size][col].is_some()
                    && grid[row][col + square_size].is_some()
                    && grid[row + square_size][col + square_size].is_some()
                {
                    num_squares += 1;
                }
            }
        }
    }

    eprintln!("Found {num_squares} squares.");

    Ok(())
}
