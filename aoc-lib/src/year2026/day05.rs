// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::collections::{HashMap, HashSet};

use crate::utils;
use anyhow::Result;
use regex::Regex;

#[derive(Debug, PartialEq, PartialOrd, Hash, Eq)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Remove,
}

impl TryFrom<&str> for Operation {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let append_regex: Regex = Regex::new(r"^\[(?<number>\d)\]$").unwrap();
        let multiply_regex: Regex =
            Regex::new(r"^\[\*(?<number>\d)\]$").unwrap();
        let divide_regex: Regex = Regex::new(r"^\[/(?<number>\d)\]$").unwrap();
        let replace_regex: Regex =
            Regex::new(r"^\[(?<source>\d)->(?<target>\d)\]$").unwrap();

        if let Some(number) = append_regex.captures(value) {
            let data: usize = number["number"].parse().unwrap();
            Ok(Operation::Append(data))
        } else if let Some(number) = multiply_regex.captures(value) {
            let data: usize = number["number"].parse().unwrap();
            Ok(Operation::Multiply(data))
        } else if let Some(number) = divide_regex.captures(value) {
            let data: usize = number["number"].parse().unwrap();
            Ok(Operation::Divide(data))
        } else if let Some(number) = replace_regex.captures(value) {
            let source: usize = number["source"].parse().unwrap();
            let target: usize = number["target"].parse().unwrap();
            Ok(Operation::Replace(source, target))
        } else {
            match value {
                "[bksp]" => Ok(Operation::Remove),
                "[oct]" => Ok(Operation::Octal),
                _ => Err("Incompatible char"),
            }
        }
    }
}

impl Operation {
    pub fn execute(&self, input: usize) -> usize {
        match self {
            Operation::Append(number) => {
                let result = format!("{input}{number}");

                if result.len() > 4 {
                    input
                } else {
                    result.parse().unwrap()
                }
            }
            Operation::Multiply(number) => {
                let result = input * number;

                if result > 9999 {
                    input
                } else {
                    result
                }
            }
            Operation::Divide(number) => input / number,
            Operation::Replace(source, target) => format!("{input}")
                .replace(
                    format!("{source}").as_str(),
                    format!("{target}").as_str(),
                )
                .parse()
                .unwrap(),
            Operation::Remove => {
                let data = format!("{input}");
                data[..data.len() - 1].parse().unwrap_or(0)
            }
            Operation::Octal => {
                let result = format!("{input:o}");

                if result.len() > 4 {
                    input
                } else {
                    result.parse().unwrap()
                }
            }
        }
    }
}

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 5)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 5 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<usize> {
    let operations: Vec<Operation> = input
        .trim()
        .split(' ')
        .map(|op| Operation::try_from(op).unwrap())
        .collect();

    let mut results: HashSet<usize> = HashSet::from([0]);
    let mut computation: HashMap<(usize, &Operation), usize> = HashMap::new();

    for _ in 0..3 {
        let previous_size = results.len();

        let mut temp_results: Vec<usize> = Vec::new();
        for result in results.iter() {
            for op in operations.iter() {
                let result = computation
                    .entry((*result, op))
                    .or_insert_with(|| op.execute(*result))
                    .to_owned();
                temp_results.push(result);
            }
        }

        temp_results.into_iter().for_each(|r| {
            results.insert(r);
        });

        if previous_size == results.len() {
            break;
        }
    }

    Ok(results.into_iter().sum())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<usize> {
    let operations: Vec<Operation> = input
        .trim()
        .split(' ')
        .map(|op| Operation::try_from(op).unwrap())
        .collect();

    let mut results: HashSet<usize> = HashSet::from([0]);
    let mut computation: HashMap<(usize, &Operation), usize> = HashMap::new();

    loop {
        let previous_size = results.len();

        let mut temp_results: Vec<usize> = Vec::new();
        for result in results.iter() {
            for op in operations.iter() {
                let result = computation
                    .entry((*result, op))
                    .or_insert_with(|| op.execute(*result))
                    .to_owned();
                temp_results.push(result);
            }
        }

        temp_results.into_iter().for_each(|r| {
            results.insert(r);
        });

        if previous_size == results.len() {
            break;
        }
    }

    Ok(results.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[bksp]", Operation::Remove)]
    #[case("[oct]", Operation::Octal)]
    #[case("[7]", Operation::Append(7))]
    #[case("[*6]", Operation::Multiply(6))]
    #[case("[/6]", Operation::Divide(6))]
    #[case("[0->3]", Operation::Replace(0, 3))]
    fn parsing(#[case] input: &str, #[case] expected: Operation) {
        assert_eq!(Operation::try_from(input).unwrap(), expected);
    }

    #[rstest]
    #[case(Operation::Remove, 10, 1)]
    #[case(Operation::Append(5), 10, 105)]
    #[case(Operation::Multiply(5), 10, 50)]
    #[case(Operation::Divide(5), 10, 2)]
    #[case(Operation::Octal, 123, 173)]
    #[case(Operation::Replace(1, 2), 10, 20)]
    #[case(Operation::Append(1), 1111, 1111)]
    #[case(Operation::Multiply(2), 6000, 6000)]
    fn executing(
        #[case] operation: Operation,
        #[case] data: usize,
        #[case] expected: usize,
    ) {
        assert_eq!(operation.execute(data), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    fn example_part_1(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(solve_part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]
    fn example_part_2(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(solve_part2(input).unwrap(), expected);
    }
}
