use std::{env, fs, path::Path};

const DIRS: [(i32, i32); 8] = [
    (-1, 1),
    (0, 1),
    (1, 1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Vec<char>> = data
        .trim()
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect();

    println!("Part1: Sum {}", find(&data).len());
    println!("Part2: Sum {}", find_and_remove(data));
}

fn find_and_remove(mut data: Vec<Vec<char>>) -> usize {
    let mut sum = 0;
    loop {
        let liftable = find(&data);
        if liftable.is_empty() {
            break;
        }
        sum += liftable.len();
        for (x, y) in liftable {
            data[y][x] = '.';
        }
    }
    sum
}

fn find(data: &[Vec<char>]) -> Vec<(usize, usize)> {
    (0..data.len())
        .flat_map(|y| {
            (0..data[y].len())
                .filter(move |&x| data[y][x] == '@')
                .filter(move |&x| count_adjacent_paper(data, x, y) < 4)
                .map(move |x| (x, y))
        })
        .collect()
}

fn count_adjacent_paper(data: &[Vec<char>], x: usize, y: usize) -> usize {
    DIRS.iter()
        .map(|(dx, dy)| {
            let (xn, yn) = (x as i32 + dx, y as i32 + dy);

            let has_paperroll_near = xn >= 0
                && yn >= 0
                && (yn as usize) < data.len()
                && (xn as usize) < data[0].len()
                && data[yn as usize][xn as usize] != '.';

            has_paperroll_near as usize
        })
        .sum()
}
