use itertools::Itertools;
use std::{collections::HashMap, env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<u64> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|n| n.trim().parse::<u64>().expect("Invalid number"))
        .collect();

    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

fn part1(data: &[u64]) {
    let s = collect_occurrence_and_sort(|v1, v2| v2.cmp(v1), data);
    println!("Product: {}", s[0] * s[1] * s[2]);
}

fn part2(data: &[u64]) {
    let s = collect_occurrence_and_sort(|v1, v2| v1.cmp(v2), data);
    println!("Product: {}", s[0] * s[1] * s[2]);
}

fn collect_occurrence_and_sort<C>(comparision: C, data: &[u64]) -> Vec<u64>
where
    C: Fn(&u64, &u64) -> std::cmp::Ordering,
{
    let mut m = HashMap::new();

    for d in data {
        m.entry(*d).and_modify(|v| *v += 1).or_insert(1);
    }

    m.into_iter()
        .sorted_by(|(_, v1), (_, v2)| comparision(v1, v2))
        .map(|(k, _)| k)
        .collect::<Vec<u64>>()
}
