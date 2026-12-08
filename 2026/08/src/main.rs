use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<&str> = data.split('\n').filter(|l| !l.is_empty()).collect();

    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

fn params<'a>(data: &'a [&str]) -> (&'a str, usize, usize) {
    let seed = data[0].split_once(':').map(|(_, r)| r.trim()).unwrap();
    let start: usize = data[1]
        .split_once(':')
        .map(|(_, r)| r.trim().parse().unwrap())
        .unwrap();
    let len: usize = data[2]
        .split_once(':')
        .map(|(_, r)| r.trim().parse().unwrap())
        .unwrap();
    (seed, start, len)
}

fn part1(data: &[&str]) {
    let (seed, start, pwlen) = params(data);
    let mut sequence: Vec<char> = seed.chars().collect();
    let mut n = 1usize;
    loop {
        if sequence.len() > start + pwlen {
            break;
        }

        (1..=n).for_each(|i| {
            sequence.push(sequence[n - 1 + n - i]);
        });
        n += 1;
    }
    println!(
        "PW: {}",
        sequence
            .into_iter()
            .skip(start - 1)
            .take(pwlen)
            .collect::<String>()
    );
}

fn part2(_data: &[&str]) {}
