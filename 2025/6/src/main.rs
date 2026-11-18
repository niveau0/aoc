use std::{env, fs, path::Path, time::Instant};

fn main() {
    let start = Instant::now();
    let (ops, numbers) = parse();
    let dur = start.elapsed();
    println!("Parse total: {:?}", dur);

    let start = Instant::now();
    task1(ops, numbers);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);

    let start = Instant::now();
    task2();
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);
}

fn parse() -> (Vec<char>, Vec<Vec<u64>>) {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let mut data = data.trim().split('\n').rev().filter(|l| !l.is_empty());
    let ops: Vec<char> = data
        .next()
        .map(|l| {
            l.split(" ")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().next().unwrap())
                .collect::<Vec<char>>()
        })
        .unwrap();
    let numbers: Vec<Vec<u64>> = data
        .map(|l| {
            l.split(" ")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<u64>>()
        })
        .collect();

    (ops, numbers)
}

fn task2() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let mut data = data.trim().split('\n').rev().filter(|l| !l.is_empty());
    let ops: Vec<char> = data
        .next()
        .map(|l| {
            l.split("")
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().next().unwrap())
                .collect::<Vec<char>>()
        })
        .unwrap();
    let grid: Vec<Vec<char>> = data
        .rev()
        .map(|l| {
            l.split("")
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().next().unwrap())
                .collect::<Vec<char>>()
        })
        .collect();

    let mut numbers: Vec<u64> = vec![];
    let mut op = ' ';
    let mut sum = 0u64;
    for ci in 0..grid[0].len() {
        let mut number = 0;
        if ci < ops.len() && !ops[ci].is_whitespace() {
            op = ops[ci];
        }
        for ri in 0..grid.len() {
            let c = grid[ri][ci];
            if c.is_whitespace() {
                continue;
            }
            number = number * 10 + c.to_digit(10).unwrap() as u64;
        }
        if number == 0 {
            let subsum = calc(&numbers, op);
            sum += subsum;
            numbers = vec![];
        } else {
            // println!("{number}");
            numbers.push(number);
        }
    }
    if !numbers.is_empty() {
        sum += calc(&numbers, op);
    }
    println!("Part2: Sum {}", sum);
}

fn calc(numbers: &[u64], op: char) -> u64 {
    match op {
        '+' => numbers.iter().sum::<u64>(),
        '*' => numbers.iter().product::<u64>(),
        _ => panic!("Illegal operator {op}"),
    }
}

fn task1(ops: Vec<char>, numbers: Vec<Vec<u64>>) {
    let sum: u64 = ops
        .iter()
        .enumerate()
        .map(|(idx, op)| match op {
            '+' => numbers.iter().map(|n| n[idx]).sum::<u64>(),
            '*' => numbers.iter().map(|n| n[idx]).product::<u64>(),
            _ => panic!("Illegal operator {op}"),
        })
        .sum();
    println!("Part1: Sum {}", sum);
}
