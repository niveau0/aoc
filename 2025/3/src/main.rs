use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Vec<u8>> = data
        .trim()
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars())
        .map(|c| {
            c.map(|c| c.to_digit(10).unwrap() as u8)
                .collect::<Vec<u8>>()
        })
        .collect();

    part1(data.clone());
    part2(data.clone());
}

fn part1(data: Vec<Vec<u8>>) {
    let sum: u32 = data
        .iter()
        .map(|data| {
            let max1 = find_next_max(data, 0, 1);
            let max2 = find_next_max(data, max1.0 + 1, 0);
            (max1.1 * 10 + *max2.1) as u32
        })
        .sum();
    println!("Part1: Sum {sum}");
}

fn part2(data: Vec<Vec<u8>>) {
    let sum: u64 = data
        .iter()
        .map(|data| {
            let acc = (0..12usize).rev().fold((0, 0u64), |acc, skip| {
                let max = find_next_max(data, acc.0, skip);
                (max.0 + 1, (acc.1 * 10 + *max.1 as u64))
            });
            acc.1
        })
        .sum();
    println!("Part2: Sum {sum}");
}

fn find_next_max(data: &[u8], until: usize, skip: usize) -> (usize, &u8) {
    data.iter()
        .enumerate()
        .rev()
        .skip(skip)
        .filter(|(i, _)| *i >= until)
        .max_by(|(_, v1), (_, v2)| v1.cmp(v2))
        .unwrap()
}
