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
        .flat_map(|l| l.split_whitespace())
        .map(|s| s.parse::<u64>().unwrap())
        .collect();

    part1(data.clone());
    part2(data.clone());
}

fn part1(data: Vec<u64>) {
    run(data, 25);
}

fn part2(data: Vec<u64>) {
    run(data, 75);
}

#[derive(Clone)]
enum Out {
    One,
    Split(u64, u64),
    Mult(u64),
}

fn run(data: Vec<u64>, runs: usize) {
    let mut cache = HashMap::<u64, u64>::new();
    for v in &data {
        cache.insert(*v, 1);
    }
    let mut updates = HashMap::<u64, u64>::new();
    for _ in 0..runs {
        for (v, c) in cache.iter_mut() {
            if *c < 1 {
                continue;
            }
            match convert(*v) {
                Out::One => {
                    updates.entry(1).and_modify(|e| *e += *c).or_insert(*c);
                }
                Out::Split(a, b) => {
                    updates.entry(a).and_modify(|e| *e += *c).or_insert(*c);
                    updates.entry(b).and_modify(|e| *e += *c).or_insert(*c);
                }
                Out::Mult(a) => {
                    updates.entry(a).and_modify(|e| *e += *c).or_insert(*c);
                }
            }
            *c = 0;
        }
        for (v, c) in updates.iter() {
            cache.entry(*v).and_modify(|e| *e += c).or_insert(*c);
        }
        updates.clear()
    }
    println!("{}", cache.values().sum::<u64>());
}

fn convert(v: u64) -> Out {
    match v {
        0 => Out::One,
        v if v >= 10 && v.ilog10() % 2 == 1 => split_num(v),
        v => Out::Mult(v * 2024),
    }
}

fn split_num(v: u64) -> Out {
    let s = v.to_string();
    Out::Split(
        s[..s.len() / 2].parse::<u64>().unwrap(),
        s[s.len() / 2..].parse::<u64>().unwrap(),
    )
}
