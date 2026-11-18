use std::{collections::HashMap, env, fs, path::Path};

use itertools::Itertools;

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let Some((rules, updates)) = data.split_once("\n\n") else {
        panic!("Wrong input?")
    };
    let rules = rules
        .split("\n")
        .map(|l| l.split_once("|").unwrap())
        .map(|(a, b)| (a.parse::<u8>().unwrap(), b.parse::<u8>().unwrap()))
        .into_group_map();
    let updates = updates
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.split(",")
                .map(|s| s.parse::<u8>().unwrap())
                .collect::<Vec<u8>>()
        })
        .collect::<Vec<Vec<u8>>>();

    println!("## Part 1");
    part1(&rules, &updates);

    println!("## Part 2");
    part2(&rules, &updates);
}

fn part1(rules: &HashMap<u8, Vec<u8>>, updates: &[Vec<u8>]) {
    let sum: u64 = updates
        .iter()
        .filter(|u| {
            u.iter().enumerate().all(|(i, d)| {
                u.iter()
                    .skip(i + 1)
                    .all(|n| rules.get(n).filter(|r| r.contains(d)).is_none())
            })
        })
        .map(|u| u[u.len() / 2] as u64)
        .sum();
    println!("{}", sum)
}

fn part2(rules: &HashMap<u8, Vec<u8>>, updates: &[Vec<u8>]) {
    let sum: u64 = updates
        .iter()
        .filter(|u| {
            u.iter().enumerate().any(|(i, d)| {
                u.iter()
                    .skip(i + 1)
                    .any(|n| rules.get(n).filter(|r| r.contains(d)).is_some())
            })
        })
        .map(|u| {
            u.iter()
                .sorted_by(|a, b| {
                    let a_before_b = rules.get(a).filter(|r| r.contains(a)).is_some();
                    let b_before_a = rules.get(b).filter(|r| r.contains(a)).is_some();

                    match (a_before_b, b_before_a) {
                        (false, true) => std::cmp::Ordering::Less,
                        (true, false) => std::cmp::Ordering::Greater,
                        _ => std::cmp::Ordering::Equal,
                    }
                })
                .cloned()
                .collect::<Vec<u8>>()
        })
        .map(|u| u[u.len() / 2] as u64)
        .sum();
    println!("{}", sum)
}
