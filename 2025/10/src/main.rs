use std::{env, fs, hash::Hash, path::Path, time::Instant};

use itertools::Itertools;

fn main() {
    let start = Instant::now();
    let data = parse();
    let dur = start.elapsed();
    println!("Parse total: {:?}", dur);

    let start = Instant::now();
    task1(data.clone());
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);

    let start = Instant::now();
    task2(data);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);
}

#[derive(Debug, Clone)]
struct Button {
    action: u64,
}

#[derive(Debug, Clone)]
struct Schema {
    indicator: u64,
    buttons: Vec<Button>,
    joltage_requirements: u64,
}

fn parse() -> Vec<Schema> {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");

    let data = data.trim().split('\n').filter(|l| !l.is_empty());
    data.map(|l| l.trim().split_once("]").unwrap())
        .map(|(indicator, rest)| (parse_indicator(&indicator[1..]), rest))
        .map(|(indicator, rest)| (indicator, rest.split_once("{").unwrap()))
        .map(|(indicator, (buttons, joltage_requirements))| Schema {
            indicator,
            buttons: parse_buttons(buttons.trim()),
            joltage_requirements: parse_joltage_requirements(joltage_requirements),
        })
        .collect()
}

fn parse_joltage_requirements(joltage_requirements: &str) -> u64 {
    0
}

fn parse_buttons(buttons: &str) -> Vec<Button> {
    buttons
        .split_whitespace()
        .map(|s| &s[1..s.len() - 1])
        .map(|s| {
            s.split(",")
                .filter(|s| !s.is_empty())
                .map(|s| s.parse::<u32>().unwrap())
                .fold(0, |acc, bit| acc + (2u64.pow(bit)))
        })
        .map(|action| Button { action })
        .collect()
}

fn parse_indicator(indicator: &str) -> u64 {
    indicator
        .chars()
        .rev()
        .map(|s| match s {
            '.' => 0,
            '#' => 1,
            _ => panic!("expected . or #, got {}", s),
        })
        .fold(0, |acc, bit| (acc << 1) | bit)
}

fn task1(data: Vec<Schema>) {
    let sum = data
        .iter()
        .map(|schema| {
            let mut min = 0;
            for r in 1..schema.buttons.len() {
                for p in schema.buttons.iter().combinations(r) {
                    let v = p.iter().fold(0, |acc, &b| acc ^ b.action);
                    if v == schema.indicator && (min == 0 || p.len() < min) {
                        min = p.len();
                    }
                }
            }
            min
        })
        .sum::<usize>();
    println!("Task 1: {}", sum);
}

fn task2(data: Vec<Schema>) {}
