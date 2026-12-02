// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;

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

fn compute_part1(programm: &str) -> u32 {
    let mut distance_travel: u32 = 0;

    for point in programm.chars().filter(|c| WAYPOINT_PATTERN.contains(*c)) {
        let current: usize = distance_travel as usize % WAYPOINT_PATTERN.len();

        let mut distance = 0;
        for i in 0..WAYPOINT_PATTERN.len() {
            let index = (i + current + 1) % 6;

            distance += 1;

            if point == WAYPOINT_PATTERN_VEC[index] {
                break;
            }
        }

        distance_travel += distance;
    }

    distance_travel
}

fn compute_part2(programm: &str) -> u32 {
    let mut distance_travel: u32 = 0;

    for point in programm.chars().filter(|c| WAYPOINT_PATTERN.contains(*c)) {
        let current: usize = distance_travel as usize % WAYPOINT_PATTERN.len();

        let mut distance = 0;
        for i in 0..WAYPOINT_PATTERN.len() {
            let index = (i + current + 1) % 6;

            distance += 1;

            if point == WAYPOINT_PATTERN_VEC[index] {
                break;
            }
        }

        distance_travel += distance;
    }

    distance_travel
}

#[cfg(test)]
mod tests {
    use super::*;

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
