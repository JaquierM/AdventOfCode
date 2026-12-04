// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::collections::HashMap;

use crate::utils;
use anyhow::Result;
use itertools::Itertools;

static WAYPOINT_PATTERN: &str = "roygbv";
static WAYPOINT_PATTERN_VEC: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 2)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 2 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    Ok(compute_part1(input))
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    Ok(compute_part2(input))
}

fn compute_part1(programe: &str) -> u32 {
    let mut distance_travel: u32 = 0;

    for point in programe.chars().filter(|c| WAYPOINT_PATTERN.contains(*c)) {
        distance_travel += distance(distance_travel, point);
    }

    distance_travel
}

fn compute_part2(programe: &str) -> u32 {
    let mut distance_travel: u32 = 0;

    let mut destination: HashMap<char, usize> = programe
        .chars()
        .filter(|c| WAYPOINT_PATTERN.contains(*c))
        .into_group_map_by(|c| *c)
        .into_iter()
        .map(|(key, value)| (key, value.len()))
        .collect();

    loop {
        let farest = destination
            .iter()
            .filter(|data| *data.1 > 0)
            .map(|(dest, number)| {
                (dest, number, distance(distance_travel, *dest))
            })
            .max_by(|a: &(&char, &usize, u32), b| a.2.cmp(&b.2));

        if let Some((dest, count, dist)) = farest {
            distance_travel += dist;
            destination.insert(*dest, count - 1);
        } else {
            break;
        }
    }

    distance_travel
}

fn distance(distance_travel: u32, next: char) -> u32 {
    let current: usize = distance_travel as usize % WAYPOINT_PATTERN.len();

    let mut distance = 0;
    for i in 0..WAYPOINT_PATTERN.len() {
        let index = (i + current + 1) % 6;

        distance += 1;

        if next == WAYPOINT_PATTERN_VEC[index] {
            break;
        }
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_valid() {
        assert_eq!(distance(0, 'r'), 6);
        assert_eq!(distance(0, 'o'), 1);
        assert_eq!(distance(0, 'y'), 2);
        assert_eq!(distance(0, 'g'), 3);
        assert_eq!(distance(0, 'b'), 4);
        assert_eq!(distance(0, 'v'), 5);

        assert_eq!(distance(1, 'r'), 5);
        assert_eq!(distance(1, 'o'), 6);
        assert_eq!(distance(1, 'y'), 1);
        assert_eq!(distance(1, 'g'), 2);
        assert_eq!(distance(1, 'b'), 3);
        assert_eq!(distance(1, 'v'), 4);

        assert_eq!(distance(2, 'r'), 4);
        assert_eq!(distance(2, 'o'), 5);
        assert_eq!(distance(2, 'y'), 6);
        assert_eq!(distance(2, 'g'), 1);
        assert_eq!(distance(2, 'b'), 2);
        assert_eq!(distance(2, 'v'), 3);

        assert_eq!(distance(3, 'r'), 3);
        assert_eq!(distance(3, 'o'), 4);
        assert_eq!(distance(3, 'y'), 5);
        assert_eq!(distance(3, 'g'), 6);
        assert_eq!(distance(3, 'b'), 1);
        assert_eq!(distance(3, 'v'), 2);

        assert_eq!(distance(4, 'r'), 2);
        assert_eq!(distance(4, 'o'), 3);
        assert_eq!(distance(4, 'y'), 4);
        assert_eq!(distance(4, 'g'), 5);
        assert_eq!(distance(4, 'b'), 6);
        assert_eq!(distance(4, 'v'), 1);

        assert_eq!(distance(5, 'r'), 1);
        assert_eq!(distance(5, 'o'), 2);
        assert_eq!(distance(5, 'y'), 3);
        assert_eq!(distance(5, 'g'), 4);
        assert_eq!(distance(5, 'b'), 5);
        assert_eq!(distance(5, 'v'), 6);

        assert_eq!(distance(6, 'r'), 6);
        assert_eq!(distance(6, 'o'), 1);
        assert_eq!(distance(6, 'y'), 2);
        assert_eq!(distance(6, 'g'), 3);
        assert_eq!(distance(6, 'b'), 4);
        assert_eq!(distance(6, 'v'), 5);

        assert_eq!(distance(7, 'r'), 5);
        assert_eq!(distance(7, 'o'), 6);
        assert_eq!(distance(7, 'y'), 1);
        assert_eq!(distance(7, 'g'), 2);
        assert_eq!(distance(7, 'b'), 3);
        assert_eq!(distance(7, 'v'), 4);
    }

    #[test]
    fn examle_1() {
        assert_eq!(compute_part1("obbvb"), 16);
    }

    #[test]
    fn examle_2() {
        assert_eq!(compute_part1("roygbv"), 11);
    }

    #[test]
    fn examle_3() {
        assert_eq!(compute_part1("vbgyor"), 30);
    }

    #[test]
    fn examle_4() {
        assert_eq!(compute_part1("vvvvvv"), 35);
    }

    #[test]
    fn examle_5() {
        assert_eq!(compute_part2("rybryb"), 32)
    }

    #[test]
    fn examle_6() {
        assert_eq!(compute_part2("vrvbvg"), 33)
    }

    #[test]
    fn examle_7() {
        assert_eq!(compute_part2("groovyyoyo"), 55)
    }

    #[test]
    fn examle_8() {
        assert_eq!(compute_part2("roygbvroygbvroygbv"), 103)
    }
}
