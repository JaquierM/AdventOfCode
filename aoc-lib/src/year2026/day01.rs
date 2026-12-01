// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::{collections::HashMap, ops::Add};

use crate::utils;
use anyhow::Result;
use itertools::Itertools;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 1)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 1 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let mut data: HashMap<i32, i32> = HashMap::default();

    input
        .lines()
        .into_iter()
        .map(|line| line.parse::<i32>().unwrap())
        .for_each(|id| {
            let count = data.entry(id).or_insert(0);
            let new_count = count.add(1);
            data.insert(id, new_count);
        });

    let result = data
        .into_iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
				.take(3)
        .map(|a| {
            println!("{a:?}");
            a.0
        })
        .reduce(|a, b| a * b)
        .unwrap();

    Ok(result)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let mut data: HashMap<i32, i32> = HashMap::default();

    input
        .lines()
        .into_iter()
        .map(|line| line.parse::<i32>().unwrap())
        .for_each(|id| {
            let count = data.entry(id).or_insert(0);
            let new_count = count.add(1);
            data.insert(id, new_count);
        });

    let result = data
        .into_iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
				.rev()
				.take(3)
        .map(|a| {
            println!("{a:?}");
            a.0
        })
        .reduce(|a, b| a * b)
        .unwrap();

    Ok(result)
}
