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

const DIRS: [(i16, i16); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

fn part1(data: &[&str]) {
    let mut sum = 0;
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            sum += find_word("XMAS", data, c, r);
        }
    }

    println!("{}", sum);
}

fn find_word(word: &str, data: &[&str], col: usize, row: usize) -> u64 {
    let mut count = 0;
    let wordlen = word.len();
    for d in DIRS.iter() {
        let mut oc = col as i16;
        let mut or = row as i16;
        let mut found = true;
        for c in 0..wordlen {
            if or < 0 || or >= data.len() as i16 || oc < 0 || oc >= data[or as usize].len() as i16 {
                found = false;
                break;
            }
            if data[or as usize].chars().nth(oc as usize) != word.chars().nth(c) {
                found = false;
                break;
            }
            oc += d.0;
            or += d.1;
        }
        if found {
            count += 1;
        }
    }
    count
}

fn part2(data: &[&str]) {
    let mut sum = 0;
    for r in 1..data.len() - 1 {
        for c in 1..data[r].len() - 1 {
            sum += find_x(data, c, r);
        }
    }

    println!("{}", sum);
}

fn find_x(data: &[&str], col: usize, row: usize) -> u64 {
    if data[row].chars().nth(col) != Some('A') {
        return 0;
    }
    match (
        data[row - 1].chars().nth(col - 1),
        data[row - 1].chars().nth(col + 1),
        data[row + 1].chars().nth(col - 1),
        data[row + 1].chars().nth(col + 1),
    ) {
        (Some('M'), Some('S'), Some('M'), Some('S')) => 1,
        (Some('M'), Some('M'), Some('S'), Some('S')) => 1,
        (Some('S'), Some('M'), Some('S'), Some('M')) => 1,
        (Some('S'), Some('S'), Some('M'), Some('M')) => 1,
        _ => 0,
    }
}
