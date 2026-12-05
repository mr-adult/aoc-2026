#![deny(clippy::pedantic)]

use std::cmp::{Ord, Ordering};
use std::collections::HashSet;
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

    let mut squares = HashSet::new();
    for urow in 0..grid.len() {
        let row = urow as i32;
        for ucol in 0..grid[urow].len() {
            if grid[urow][ucol].is_none() {
                continue;
            }

            let col = ucol as i32;
            let row_limit = grid.len() as i32 - 1 - row;
            let col_limit = grid[urow].len() as i32 - 1 - col;
            let limit = row_limit.min(col_limit);

            let dy_range = (-(row.min(col)))..=(limit as i32);
            for dy in dy_range {
                let upper_bound = if dy < 0 { limit + dy } else { limit };
                for dx in 1..=upper_bound {
                    let square = Square::from([
                        Point { x: col, y: row },
                        Point {
                            x: col + dx,
                            y: row + dy,
                        },
                        Point {
                            x: col + dx - dy,
                            y: row + dy + dx,
                        },
                        Point {
                            x: col - dy,
                            y: row + dx,
                        },
                    ]);

                    if square.points.iter().any(|pt| {
                        pt.x < 0
                            || pt.x >= grid.len() as i32
                            || pt.y < 0
                            || pt.y >= grid[urow].len() as i32
                    }) {
                        continue;
                    }

                    if square
                        .points
                        .iter()
                        .all(|pt| grid[pt.y as usize][pt.x as usize].is_some())
                    {
                        squares.insert(square);
                    }
                }
            }
        }
    }

    eprintln!("{squares:#?}");
    eprintln!("Found {} squares.", squares.len());

    Ok(())
}

#[derive(PartialEq, Eq, Hash, Debug)]
struct Square {
    points: [Point; 4],
}

impl From<[Point; 4]> for Square {
    fn from(mut points: [Point; 4]) -> Self {
        points.sort();
        Self { points }
    }
}

#[derive(PartialEq, Eq, Hash, Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Point) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Point) -> Ordering {
        match self.x.cmp(&other.x) {
            Ordering::Equal => {}
            ordering => return ordering,
        }

        self.y.cmp(&other.y)
    }
}

