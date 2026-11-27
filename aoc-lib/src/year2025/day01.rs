// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;
use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug)]
struct State {
    code: i32,
    position: i32,
}

#[derive(Debug)]
struct Movement {
    step: i32,
}

impl Default for State {
    fn default() -> Self {
        State {
            code: 0,
            position: 50,
        }
    }
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code)
    }
}

impl FromStr for Movement {
    type Err = ParseIntError;

    fn from_str(raw: &str) -> Result<Self, ParseIntError> {
        let m = String::from(raw);
        let (direction, number) = m.split_at(1);
        let step = number.parse::<i32>()?;

        let step = match direction {
            "L" => -step,
            "R" => step,
            _ => step,
        };

        Ok(Movement { step })
    }
}

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2025, 1)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 1 / Year 2025");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    Ok(input
        .lines()
        .into_iter()
        .map(move |data| Movement::from_str(data).expect("Invalid movement"))
        .fold(State::default(), move |state, movement| {
            let mut new_position = state.position + (movement.step % 100);
            let mut new_code = state.code;

            if new_position > 99 {
                new_position -= 100;
            } else if new_position < 0 {
                new_position += 100;
            }

            if new_position == 0 && state.position != 0 {
                new_code += 1;
            }

            State {
                code: new_code,
                position: new_position,
            }
        }))
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    Ok(input
        .lines()
        .into_iter()
        .map(move |data| Movement::from_str(data).expect("Invalid movement"))
        .fold(State::default(), move |state, movement| {
            let mut new_position = state.position + (movement.step % 100);
            let mut new_code = state.code + (movement.step.abs() / 100);

            if new_position == 0 && state.position != 0 {
                new_code += 1;
            }

            if new_position > 99 {
                new_position -= 100;
                if state.position != 0 {
                    new_code += 1;
                }
            } else if new_position < 0 {
                new_position += 100;
                if state.position != 0 {
                    new_code += 1;
                }
            }

            State {
                code: new_code,
                position: new_position,
            }
        }))
}
