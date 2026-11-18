use std::{collections::HashMap, env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Spec> = data
        .split("\n\n")
        .filter(|blk| !blk.is_empty())
        .map(|blk| blk.split('\n'))
        .map(|mut blk| {
            parse_spec(
                blk.next().unwrap(),
                blk.next().unwrap(),
                blk.next().unwrap(),
            )
        })
        .collect();

    part1(&data.clone());
    part2(&data.clone());
}

#[derive(Debug, Clone)]
struct Spec {
    a: (f64, f64),
    b: (f64, f64),
    prize: (f64, f64),
}

fn parse_spec(button_a: &str, button_b: &str, prize: &str) -> Spec {
    Spec {
        a: button_a
            .strip_prefix("Button A: X+")
            .unwrap()
            .split_once(", Y+")
            .map(|(x, y)| (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap()))
            .unwrap(),
        b: button_b
            .strip_prefix("Button B: X+")
            .unwrap()
            .split_once(", Y+")
            .map(|(x, y)| (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap()))
            .unwrap(),
        prize: prize
            .strip_prefix("Prize: X=")
            .unwrap()
            .split_once(", Y=")
            .map(|(x, y)| (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap()))
            .unwrap(),
    }
}

fn solve(spec: &Spec) -> (f64, f64) {
    // px = a*x1 + b*x2
    // py = a*y1 + b*y2
    // =>
    // py - b*y2 = a*y1
    // (py - b*y2) / y1 = a
    // =>
    // px = ((py - b*y2) / y1) * x1 + b * x2
    // px = (py*x1 - b*y2*x1) / y1 + b * x2
    // px * y1 = (py*x1 - b*y2*x1) + b * x2 * y1
    // px * y1 - py * x1 = -b*y2*x1 + b * x2 * y1
    // px * y1 - py * x1 = b * (-y2*x1 + x2 * y1)
    // (px * y1 - py * x1) / (-y2*x1 + x2 * y1) = b

    let b = (spec.prize.0 * spec.a.1 - spec.prize.1 * spec.a.0)
        / (-spec.b.1 * spec.a.0 + spec.b.0 * spec.a.1);
    let a = (spec.prize.1 - b * spec.b.1) / spec.a.1;
    (a, b)
}

fn part1(data: &Vec<Spec>) {
    let sum = data
        .iter()
        .map(|spec| {
            let (a, b) = solve(spec);
            if a.ceil() == a && b.ceil() == b {
                Some((a * 3.0 + b) as u64)
            } else {
                None
            }
        })
        .flatten()
        .sum::<u64>();
    println!("{}", sum);
}

fn part2(data: &Vec<Spec>) {
    let sum = data
        .iter()
        .map(|spec| {
            let mut spec = spec.clone();
            spec.prize.0 += 10000000000000f64;
            spec.prize.1 += 10000000000000f64;
            let (a, b) = solve(&spec);
            if a.ceil() == a && b.ceil() == b {
                Some((a * 3.0 + b) as u64)
            } else {
                None
            }
        })
        .flatten()
        .sum::<u64>();
    println!("{}", sum);
}
