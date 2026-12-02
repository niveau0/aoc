use std::{env, fs, iter, path::Path};

use itertools::Itertools;

struct Robot {}

impl Robot {
    fn new() -> Self {
        Self {}
    }

    fn run(&self, program: &str) {
        let mut position = 'r';
        let mut distance = 0;
        for instruction in program.chars() {
            distance += calc_distance(position, &instruction);
            position = instruction;
        }
        println!("Total distance: {}", distance);
    }

    fn run_best(&self, program: &str) {
        let mut left_instructions = program.chars().collect::<Vec<char>>();
        let mut position = 'r';
        let mut distance = 0;

        while !left_instructions.is_empty() {
            let best = left_instructions
                .iter()
                .enumerate()
                .max_by(|a, b| calc_distance(position, a.1).cmp(&calc_distance(position, b.1)));
            if let Some((i, c)) = best {
                distance += calc_distance(position, c);
                position = left_instructions[i];
                left_instructions.remove(i);
            }
        }
        println!("Total distance: {}", distance);
    }
}

fn calc_distance(position: char, instruction: &char) -> usize {
    match (position, instruction) {
        ('r', 'o') | ('o', 'y') | ('y', 'g') | ('g', 'b') | ('b', 'v') | ('v', 'r') => 1,
        ('r', 'y') | ('o', 'g') | ('y', 'b') | ('g', 'v') | ('b', 'r') | ('v', 'o') => 2,
        ('r', 'g') | ('o', 'b') | ('y', 'v') | ('g', 'r') | ('b', 'o') | ('v', 'y') => 3,
        ('r', 'b') | ('o', 'v') | ('y', 'r') | ('g', 'o') | ('b', 'y') | ('v', 'g') => 4,
        ('r', 'v') | ('o', 'r') | ('y', 'o') | ('g', 'y') | ('b', 'g') | ('v', 'b') => 5,
        ('r', 'r') | ('o', 'o') | ('y', 'y') | ('g', 'g') | ('b', 'b') | ('v', 'v') => 6,
        _ => panic!("Invalid instruction: {} -> {}", position, instruction),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data = data.trim_end();

    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

fn part1(data: &str) {
    let robot = Robot::new();
    robot.run(data);
}

fn part2(data: &str) {
    let robot = Robot::new();
    robot.run_best(data);
}
