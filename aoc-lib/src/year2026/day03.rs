// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::collections::HashMap;

use crate::utils;
use anyhow::Result;
use itertools::{Itertools, merge};

#[derive(Debug, PartialEq, Eq, PartialOrd, Hash)]
struct Tree {
    x: usize, // line
    y: usize, // column
}

impl Tree {
    pub fn new(x: usize, y: usize) -> Self {
        Tree { x, y }
    }

    pub fn same_line(&self, other: &Tree) -> bool {
        self.x == other.x
    }

    pub fn same_column(&self, other: &Tree) -> bool {
        self.y == other.y
    }

    pub fn distance(&self, other: &Tree) -> Option<usize> {
        if self.same_column(other) {
            Some(0)
        } else if self.same_line(other) {
            Some(0)
        } else {
            None
        }
    }
}

#[derive(Debug, PartialEq)]
struct Square<'a> {
    trees: &'a [Tree],
}

impl Square<'_> {
    pub fn contain(&self, tree: &Tree) -> bool {
        self.trees.contains(tree)
    }
}

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 3)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 3 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    Ok(count_square(input))
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    Ok(0)
}

fn parse(input: &str) -> Vec<Tree> {
    let mut forest: Vec<Tree> = Vec::new();

    for (x, line) in input.lines().enumerate() {
        if line.is_empty() {
            continue;
        }

        for (y, c) in line.trim().chars().enumerate() {
            if c == '#' {
                forest.push(Tree::new(x, y))
            }
        }
    }

    forest
}

fn detect_square(forest: &[Tree]) -> Vec<Square<'_>> {
    for tree in forest {
        let possible_column_corner =
            forest.iter().filter(|t| t.same_column(tree) && *t != tree);
        let possible_line_corner =
            forest.iter().filter(|t| t.same_line(tree) && *t != tree);

        let test: HashMap<Option<usize>, Vec<&Tree>> =
            merge(possible_column_corner, possible_line_corner)
                .into_group_map_by(|t| tree.distance(t));

								println!("Group {test:?}");

        let test: Vec<(&Tree, &Tree)> = test.iter()
            .filter(|data| data.0.is_some())
            .map(|data| (data.1[0], data.1[1]))
						.collect();

						println!("Dist {test:?}");
    }

    vec![]
}

fn count_square(input: &str) -> usize {
    let forest = parse(input);
    println!("Forest: {forest:?}");
    detect_square(&forest).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_parse() {
        assert_eq!(
            parse("#...#\n.....\n.....\n.....\n#...#"),
            vec![
                Tree::new(0, 0),
                Tree::new(0, 4),
                Tree::new(4, 0),
                Tree::new(4, 4)
            ]
        );
        assert_eq!(
            parse(".#..#\n.....\n.....\n.#..#\n....."),
            vec![
                Tree::new(0, 1),
                Tree::new(0, 4),
                Tree::new(3, 1),
                Tree::new(3, 4)
            ]
        );
        assert_eq!(
            parse(".....\n.....\n.##..\n.##..\n....."),
            vec![
                Tree::new(2, 1),
                Tree::new(2, 2),
                Tree::new(3, 1),
                Tree::new(3, 2)
            ]
        );
        assert_eq!(
            parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#"),
            vec![
                Tree::new(0, 0),
                Tree::new(0, 2),
                Tree::new(0, 3),
                Tree::new(0, 4),
                Tree::new(1, 1),
                Tree::new(1, 2),
                Tree::new(1, 4),
                Tree::new(2, 0),
                Tree::new(2, 1),
                Tree::new(2, 3),
                Tree::new(2, 4),
                Tree::new(3, 1),
                Tree::new(3, 3),
                Tree::new(4, 1),
                Tree::new(4, 2),
                Tree::new(4, 4),
            ]
        );
    }

    #[test]
    fn simple_square() {
        assert_eq!(count_square("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(count_square(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(count_square(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(count_square("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    }
}
