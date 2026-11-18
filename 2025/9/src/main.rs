use std::{env, fs, hash::Hash, path::Path, time::Instant};

fn main() {
    let start = Instant::now();
    let squares = parse();
    let dur = start.elapsed();
    println!("Parse total: {:?}", dur);

    let start = Instant::now();
    task1(squares.clone());
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);

    let start = Instant::now();
    task2(squares);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct Square {
    x: i64,
    y: i64,
}

fn parse() -> Vec<Square> {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");

    let data = data.trim().split('\n').filter(|l| !l.is_empty());
    data.map(|l| l.trim().split_once(",").unwrap())
        .map(|(x, y)| Square {
            x: x.parse::<i64>().unwrap(),
            y: y.parse::<i64>().unwrap(),
        })
        .collect()
}

fn task1(squares: Vec<Square>) {
    let mut max = 0;
    for i in 0..squares.len() - 1 {
        for j in i + 1..squares.len() {
            let size = ((squares[i].x - squares[j].x).abs() + 1)
                * ((squares[i].y - squares[j].y).abs() + 1);
            if size > max {
                max = size;
            }
        }
    }
    println!("Size 1: {max}");
}

fn task2(squares: Vec<Square>) {
    let mut max = 0;
    for i in 0..squares.len() - 1 {
        for j in i + 1..squares.len() {
            let size = ((squares[i].x - squares[j].x).abs() + 1)
                * ((squares[i].y - squares[j].y).abs() + 1);
            if size > max {
                max = size;
            }
        }
    }
    println!("Size 2: {max}");
}
