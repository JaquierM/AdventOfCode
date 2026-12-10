// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::fmt::Display;

use crate::utils;
use anyhow::Result;
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Hash)]
enum Barcode {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl TryFrom<char> for Barcode {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Barcode::Red),
            'o' => Ok(Barcode::Orange),
            'y' => Ok(Barcode::Yellow),
            'g' => Ok(Barcode::Green),
            'b' => Ok(Barcode::Blue),
            'v' => Ok(Barcode::Violet),
            '?' => Ok(Barcode::Any),
            _ => Err("Incompatible char"),
        }
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let symbol = match self {
            Barcode::Red => 'r',
            Barcode::Orange => 'o',
            Barcode::Yellow => 'y',
            Barcode::Green => 'g',
            Barcode::Blue => 'b',
            Barcode::Violet => 'v',
            Barcode::Any => '?',
        };
        write!(f, "{}", symbol)
    }
}

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 4)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 4 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<usize> {
    let barcodes = parse(input);
    let mut result = 0;

    for code in barcodes {
        result += count_min_instruction(code);
    }

    Ok(result)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<usize> {
    let barcodes = parse(input);

    let result = count_min_instruction(barcodes.into_iter().concat());

    Ok(result)
}

fn count_min_instruction(code: Vec<Barcode>) -> usize {
    for i in 1..code.len() + 1 {
        let valid = code
            .iter()
            .enumerate()
            .map(|(index, code)| (index % i, code))
            .into_group_map_by(|(key, _)| *key)
            .into_values()
            .map(|d| d.into_iter().map(|(_, b)| b).collect())
            .all(|data: Vec<&Barcode>| is_all_same(data));

        if valid {
            return i;
        }
    }
    0
}

fn is_all_same(data: Vec<&Barcode>) -> bool {
    let source = data.iter().find(|element| ***element != Barcode::Any);

    if let Some(source) = source {
        data.iter()
            .all(|element| element == source || **element == Barcode::Any)
    } else {
        true
    }
}

fn parse(input: &str) -> Vec<Vec<Barcode>> {
    input
        .lines()
        .map(|line| line.trim().chars().flat_map(Barcode::try_from).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case("br", 2)]
    fn simple_count(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(solve_part1(input).unwrap(), expected);
    }
}
