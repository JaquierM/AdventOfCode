use std::collections::HashMap;

use crate::utils;
use anyhow::{Ok, Result};
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Hash)]
struct Light {
    id: usize,
    connected: Vec<usize>,
}

impl Light {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            connected: Vec::new(),
        }
    }

    pub fn from(id: usize, connected: Vec<usize>) -> Self {
        Self { id, connected }
    }

    pub fn add_connection(&mut self, light: usize) {
        if !self.connected.contains(&light) {
            self.connected.push(light);

            self.connected.sort();
        }
    }

    pub fn add_connections(&mut self, lights: &Vec<usize>) {
        for light in lights {
            if !self.connected.contains(light) {
                self.connected.push(*light);
            }
        }

        self.connected.sort();
    }

    pub fn remove_connection(&mut self, light: &Light) {
        self.connected.retain(|value| *value != light.id);
    }

    pub fn count_connection(&self) -> usize {
        self.connected.len()
    }
}

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 6)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 6 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve_part1(input: &str) -> Result<usize> {
    let mut lights = parse(input);

    loop {
        let test: Vec<&Light> = lights
            .values()
            .filter(|light| light.count_connection() == 4)
            .collect();
        if test.len() == 1 {
            return Ok(test.first().unwrap().id);
        }

        let edges: Vec<usize> = lights
            .values()
            .filter(|light| {
                light.count_connection() == 2 || light.count_connection() == 1
            })
            .map(|light| light.id)
            .collect();

        for edge in edges {
            let removed = lights.remove(&edge);
            if let Some(light) = removed {
                for connected in &light.connected{
                    lights.entry(*connected).and_modify(|l| l.remove_connection(&light));
                }
            }
        }
    }
}

fn solve_part2(_input: &str) -> Result<usize> {
    Ok(0)
}

fn parse(input: &str) -> HashMap<usize, Light> {
    let mut lights: HashMap<usize, Light> = HashMap::new();

    input.lines().map(|line| line.trim()).for_each(|line| {
        let split: Vec<&str> = line.split('-').collect();
        let id: usize = split.first().unwrap().parse().unwrap();
        let connections: Vec<usize> = split
            .last()
            .unwrap()
            .split(',')
            .map(|link| link.parse::<usize>().unwrap())
            .sorted()
            .collect();

        lights
            .entry(id)
            .and_modify(|light| light.add_connections(&connections))
            .or_insert_with(|| Light::from(id, connections.clone()));

        connections.into_iter().for_each(|link| {
            lights
                .entry(link)
                .and_modify(|light| light.add_connection(id))
                .or_insert_with(|| Light::from(link, Vec::from([id])));
        });
    });

    lights
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let mut light1 = Light::new(1);
        let mut light2 = Light::new(2);
        let mut light3 = Light::new(3);
        let mut light4 = Light::new(4);
        let mut light5 = Light::new(5);
        let mut light6 = Light::new(6);
        let mut light7 = Light::new(7);
        let mut light8 = Light::new(8);
        let mut light9 = Light::new(9);

        light1.add_connection(light4.id);
        light1.add_connection(light3.id);
        light1.add_connection(light6.id);
        light2.add_connection(light9.id);
        light2.add_connection(light5.id);
        light3.add_connection(light1.id);
        light3.add_connection(light8.id);
        light4.add_connection(light1.id);
        light4.add_connection(light9.id);
        light5.add_connection(light2.id);
        light5.add_connection(light6.id);
        light5.add_connection(light7.id);
        light6.add_connection(light9.id);
        light6.add_connection(light1.id);
        light6.add_connection(light8.id);
        light6.add_connection(light5.id);
        light7.add_connection(light5.id);
        light7.add_connection(light8.id);
        light8.add_connection(light3.id);
        light8.add_connection(light6.id);
        light8.add_connection(light7.id);
        light9.add_connection(light4.id);
        light9.add_connection(light6.id);
        light9.add_connection(light2.id);

        assert_eq!(
            parse("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n"),
            HashMap::from([
                (1, light1),
                (2, light2),
                (3, light3),
                (4, light4),
                (5, light5),
                (6, light6),
                (7, light7),
                (8, light8),
                (9, light9)
            ])
        );
    }

    #[test]
    fn example_part_1() {
        assert_eq!(
            solve_part1("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n")
                .unwrap(),
            6
        );
    }
}
