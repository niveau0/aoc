use std::{env, fs, path::Path};

use itertools::Itertools;

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<(u64, u64)> = data
        .trim()
        .split(',')
        .filter(|l| !l.is_empty())
        .map(|l| l.split_once('-').unwrap())
        .map(|(a, b)| (a.parse::<u64>().unwrap(), b.parse::<u64>().unwrap()))
        .collect();

    part1(data.clone());
    part2(data.clone());
}

fn part1(data: Vec<(u64, u64)>) {
    let mut sum = 0;
    for (s, e) in data {
        if s > e {
            panic!("Invalid range");
        }

        for n in s..=e {
            let nlen = numlen(n) as u32;
            if !nlen.is_multiple_of(2) {
                continue;
            }
            let pre = n / (10u64.pow(nlen / 2));
            let suf = n % (10u64.pow(nlen / 2));
            if pre == suf {
                sum += n;
            }
        }
    }
    println!("Part1: Sum {sum}");
}

fn part2(data: Vec<(u64, u64)>) {
    let mut sum = 0;
    for (s, e) in data.clone() {
        if s > e {
            panic!("Invalid range");
        }

        for n in s..=e {
            if is_seq(n) {
                sum += n;
            }
        }
    }
    println!("Part2: Sum {sum}");
}

fn is_seq(n: u64) -> bool {
    let nstr = n.to_string();
    let nlen = nstr.len();
    if nlen == 1 {
        return false;
    }
    for l in 1..=(nlen / 2) {
        if !nlen.is_multiple_of(l) {
            continue;
        }
        let chunks = nstr
            .chars()
            .chunks(l)
            .into_iter()
            .map(|mut c| c.join(""))
            .collect::<Vec<String>>();
        let mut iter = chunks.iter();
        let first = iter.next().unwrap();
        if iter.all(|s| s == first) {
            return true;
        }
    }
    false
}

fn numlen(n: u64) -> usize {
    if n == 0 {
        return 1;
    }
    let mut c = 1;
    let mut n = n;
    loop {
        if n < 10 {
            return c;
        }
        c += 1;
        n /= 10;
    }
}
