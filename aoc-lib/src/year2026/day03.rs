// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::collections::HashSet;

use crate::utils;
use anyhow::Result;
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

    pub fn distance(&self, other: &Tree) -> Option<isize> {
        if self.same_column(other) {
            Some((self.x as isize - other.x as isize).abs())
        } else if self.same_line(other) {
            Some((self.y as isize - other.y as isize).abs())
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Square<'a> {
    trees: Vec<&'a Tree>,
}

impl<'a> Square<'a> {
    pub fn new(trees: Vec<&'a Tree>) -> Option<Square<'a>> {
        let test: Vec<isize> = trees
            .iter()
            .permutations(2)
            .filter_map(|t| t.first().unwrap().distance(t.last().unwrap()))
            .collect();

        if test.len() != 8 || test.iter().unique().count() != 1 {
            None
        } else {
            Some(Self {
                trees: trees.into_iter().sorted().collect(),
            })
        }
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
    forest
        .iter()
        .permutations(4)
        .filter_map(Square::new)
        .unique()
        .collect()
}

fn detect_square_v2(forest: &[Tree]) -> Vec<Square<'_>> {
    let mut squares: Vec<Square> = Vec::new();
    let mut fully_processed = HashSet::new();

    for tree in forest {
        let test = forest
            .iter()
            .filter(|t| *t != tree && !fully_processed.contains(t))
            .filter(|t| tree.same_line(t) || tree.same_column(t))
            .into_group_map_by(|t| tree.distance(t));
        let test2: Vec<(&Option<isize>, &Vec<&Tree>)> =
            test.iter().filter(|corner| corner.1.len() == 2).collect();

        for (_, corners) in test2 {
            let new_corner = Tree::new(
                corners.last().unwrap().x,
                corners.first().unwrap().y,
            );

            if forest.contains(&new_corner) {
                squares.push(
                    Square::new(vec![
                        tree,
                        forest.iter().find(|t| *t == &new_corner).unwrap(),
                        corners.first().unwrap(),
                        corners.last().unwrap(),
                    ])
                    .unwrap(),
                );
            }
        }

        fully_processed.insert(tree);
    }

    squares
}

fn count_square(input: &str) -> usize {
    let forest = parse(input);
    detect_square_v2(&forest).len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{DefaultHasher, Hash, Hasher};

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
        assert_eq!(count_square("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(count_square("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            count_square(
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"
            ),
            2
        );
        assert_eq!(count_square(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
        assert_eq!(count_square("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(count_square("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn square_equal() {
        let tree1 = Tree::new(0, 0);
        let tree2 = Tree::new(1, 1);

        assert_eq!(Square::new(vec![&tree1]), Square::new(vec![&tree1]));
        assert_eq!(
            Square::new(vec![&tree2, &tree1]),
            Square::new(vec![&tree1, &tree2])
        );
    }

    #[test]
    fn square_hash() {
        let tree1 = Tree::new(0, 0);
        let tree2 = Tree::new(1, 1);

        let mut hasher1 = DefaultHasher::new();
        let mut hasher2 = DefaultHasher::new();

        Square::new(vec![&tree2, &tree1]).hash(&mut hasher1);
        Square::new(vec![&tree1, &tree2]).hash(&mut hasher2);

        assert_eq!(hasher1.finish(), hasher2.finish());
    }
}
