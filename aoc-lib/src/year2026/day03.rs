// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::collections::HashSet;

use crate::utils;
use anyhow::Result;
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Tree {
    x: isize, // line
    y: isize, // column
}

impl Tree {
    pub fn new(x: isize, y: isize) -> Option<Self> {
        if x >= 0 && y >= 0 {
            Some(Tree { x, y })
        } else {
            None
        }
    }

    pub fn same_line(&self, other: &Tree) -> bool {
        self.x == other.x
    }

    pub fn same_column(&self, other: &Tree) -> bool {
        self.y == other.y
    }

    pub fn distance(&self, other: &Tree) -> Option<isize> {
        if self.same_column(other) {
            Some((self.x - other.x).abs())
        } else if self.same_line(other) {
            Some((self.y - other.y).abs())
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
    pub fn new(trees: Vec<&'a Tree>) -> Square<'a> {
        Self {
            trees: trees.into_iter().sorted().collect(),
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
    let forest = parse(input);
    let count = detect_square_align(&forest).len();
    Ok(count)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let forest = parse(input);
    let count = detect_square(&forest).len();
    Ok(count)
}

fn parse(input: &str) -> Vec<Tree> {
    let mut forest: Vec<Tree> = Vec::new();

    for (x, line) in input.lines().enumerate() {
        if line.is_empty() {
            continue;
        }

        for (y, c) in line.trim().chars().enumerate() {
            if c == '#' {
                forest.push(Tree::new(x as isize, y as isize).unwrap())
            }
        }
    }

    forest
}

fn detect_square_align(forest: &[Tree]) -> Vec<Square<'_>> {
    let mut squares: Vec<Square> = Vec::new();
    let mut fully_processed = HashSet::new();

    for tree in forest {
        let valid_trees = forest
            .iter()
            .filter(|t| *t != tree && !fully_processed.contains(t))
            .filter(|t| tree.same_line(t) || tree.same_column(t))
            .into_group_map_by(|t| tree.distance(t));
        let valid_corners: Vec<(&Option<isize>, &Vec<&Tree>)> = valid_trees
            .iter()
            .filter(|corner| corner.1.len() == 2)
            .collect();

        for (_, corners) in valid_corners {
            let new_corner = Tree::new(
                corners.last().unwrap().x,
                corners.first().unwrap().y,
            )
            .unwrap();

            if forest.contains(&new_corner) {
                squares.push(Square::new(vec![
                    tree,
                    forest.iter().find(|t| *t == &new_corner).unwrap(),
                    corners.first().unwrap(),
                    corners.last().unwrap(),
                ]));
            }
        }

        fully_processed.insert(tree);
    }

    squares
}

fn detect_square(forest: &[Tree]) -> Vec<Square<'_>> {
    let mut squares: Vec<Square> = Vec::new();
    let mut fully_processed = HashSet::new();

    for tree in forest {
        forest
            .iter()
            .filter(|t| *t != tree && !fully_processed.contains(t))
            .map(|t| (vec![t], rotate_90((t.x - tree.x, t.y - tree.y))))
            .filter_map(|(mut trees, vector)| {
                let current = trees.last().unwrap();
                let new_tree =
                    Tree::new(current.x + vector.0, current.y + vector.1);

                if new_tree.is_none()
                    || fully_processed.contains(&new_tree.as_ref().unwrap())
                {
                    None
                } else {
                    forest
                        .iter()
                        .find(|t| *t == new_tree.as_ref().unwrap())
                        .map(|t| {
                            trees.push(t);
                            (trees, rotate_90(vector))
                        })
                }
            })
            .filter_map(|(mut trees, vector)| {
                let current = trees.last().unwrap();
                let new_tree =
                    Tree::new(current.x + vector.0, current.y + vector.1);

                if new_tree.is_none()
                    || fully_processed.contains(&new_tree.as_ref().unwrap())
                {
                    None
                } else {
                    forest
                        .iter()
                        .find(|t| *t == new_tree.as_ref().unwrap())
                        .map(|t| {
                            trees.push(t);
                            (trees, vector)
                        })
                }
            })
            .map(|(mut trees, _)| {
                trees.push(tree);
                trees
            })
            .map(Square::new)
            .for_each(|s| squares.push(s));

        fully_processed.insert(tree);
    }

    squares
}

fn rotate_90(vector: (isize, isize)) -> (isize, isize) {
    (-(vector.1), vector.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{DefaultHasher, Hash, Hasher};

    fn count_square_align(input: &str) -> usize {
        let forest = parse(input);
        detect_square_align(&forest).len()
    }

    fn count_square(input: &str) -> usize {
        let forest = parse(input);
        detect_square(&forest).len()
    }

    #[test]
    fn simple_parse() {
        assert_eq!(
            parse("#...#\n.....\n.....\n.....\n#...#"),
            vec![
                Tree::new(0, 0).unwrap(),
                Tree::new(0, 4).unwrap(),
                Tree::new(4, 0).unwrap(),
                Tree::new(4, 4).unwrap()
            ]
        );
        assert_eq!(
            parse(".#..#\n.....\n.....\n.#..#\n....."),
            vec![
                Tree::new(0, 1).unwrap(),
                Tree::new(0, 4).unwrap(),
                Tree::new(3, 1).unwrap(),
                Tree::new(3, 4).unwrap()
            ]
        );
        assert_eq!(
            parse(".....\n.....\n.##..\n.##..\n....."),
            vec![
                Tree::new(2, 1).unwrap(),
                Tree::new(2, 2).unwrap(),
                Tree::new(3, 1).unwrap(),
                Tree::new(3, 2).unwrap()
            ]
        );
        assert_eq!(
            parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#"),
            vec![
                Tree::new(0, 0).unwrap(),
                Tree::new(0, 2).unwrap(),
                Tree::new(0, 3).unwrap(),
                Tree::new(0, 4).unwrap(),
                Tree::new(1, 1).unwrap(),
                Tree::new(1, 2).unwrap(),
                Tree::new(1, 4).unwrap(),
                Tree::new(2, 0).unwrap(),
                Tree::new(2, 1).unwrap(),
                Tree::new(2, 3).unwrap(),
                Tree::new(2, 4).unwrap(),
                Tree::new(3, 1).unwrap(),
                Tree::new(3, 3).unwrap(),
                Tree::new(4, 1).unwrap(),
                Tree::new(4, 2).unwrap(),
                Tree::new(4, 4).unwrap(),
            ]
        );
    }

    #[test]
    fn simple_square() {
        assert_eq!(count_square_align("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(count_square_align(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(count_square_align(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(count_square_align("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
        assert_eq!(count_square_align("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(count_square_align("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            count_square_align(
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"
            ),
            2
        );
        assert_eq!(count_square_align(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
        assert_eq!(count_square_align("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(count_square_align("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn rotated_square() {
        assert_eq!(count_square("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(count_square(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(count_square("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            count_square(
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#...."
            ),
            1
        );
        assert_eq!(
            count_square(
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"
            ),
            6
        );
        assert_eq!(
            count_square(
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."
            ),
            6
        );
        assert_eq!(count_square("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            count_square(
                "#######\n#######\n#######\n#######\n#######\n#######\n#######"
            ),
            196
        );
    }

    #[test]
    fn square_equal() {
        let tree1 = Tree::new(0, 0).unwrap();
        let tree2 = Tree::new(1, 1).unwrap();

        assert_eq!(Square::new(vec![&tree1]), Square::new(vec![&tree1]));
        assert_eq!(
            Square::new(vec![&tree2, &tree1]),
            Square::new(vec![&tree1, &tree2])
        );
    }

    #[test]
    fn square_hash() {
        let tree1 = Tree::new(0, 0).unwrap();
        let tree2 = Tree::new(1, 1).unwrap();

        let mut hasher1 = DefaultHasher::new();
        let mut hasher2 = DefaultHasher::new();

        Square::new(vec![&tree2, &tree1]).hash(&mut hasher1);
        Square::new(vec![&tree1, &tree2]).hash(&mut hasher2);

        assert_eq!(hasher1.finish(), hasher2.finish());
    }
}
