use std::{collections::HashSet, env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let map: Vec<Vec<u8>> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(|l| l as u8 - b'0').collect::<Vec<u8>>())
        .collect();

    part1(&map);

    part2(&map);
}

fn part1(map: &Vec<Vec<u8>>) {
    let mut sum = 0;
    for r in 0..map.len() {
        for c in 0..map[r].len() {
            if map[r][c] != 0 {
                continue;
            }
            sum += find_path(map, c, r, 0, &mut HashSet::new()).len();
        }
    }

    println!("{}", sum)
}

fn part2(map: &Vec<Vec<u8>>) {
    let mut sum = 0;
    for r in 0..map.len() {
        for c in 0..map[r].len() {
            if map[r][c] != 0 {
                continue;
            }
            sum += find_path_rating(map, c, r, 0).len();
        }
    }

    println!("{}", sum)
}

const DIRS: [(i16, i16); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

fn find_path(
    map: &Vec<Vec<u8>>,
    col: usize,
    row: usize,
    value: u8,
    visited: &mut HashSet<(usize, usize)>,
) -> Vec<(usize, usize)> {
    if value == 9 {
        if visited.contains(&(col, row)) {
            return vec![];
        }
        visited.insert((col, row));
        return vec![(col, row)];
    }
    let w = map[0].len();
    let h = map[0].len();
    let paths: Vec<(usize, usize)> = DIRS
        .iter()
        .map(|(dx, dy)| match (col as i16 + dx, row as i16 + dy) {
            (c, r) if in_map(c, r, w, h) && map[r as usize][c as usize] == value + 1 => {
                find_path(map, c as usize, r as usize, value + 1, visited)
            }
            _ => vec![],
        })
        .flatten()
        .collect();
    paths
}

fn find_path_rating(map: &Vec<Vec<u8>>, col: usize, row: usize, value: u8) -> Vec<(usize, usize)> {
    if value == 9 {
        return vec![(col, row)];
    }
    let w = map[0].len();
    let h = map[0].len();
    let paths: Vec<(usize, usize)> = DIRS
        .iter()
        .map(|(dx, dy)| match (col as i16 + dx, row as i16 + dy) {
            (c, r) if in_map(c, r, w, h) && map[r as usize][c as usize] == value + 1 => {
                find_path_rating(map, c as usize, r as usize, value + 1)
            }
            _ => vec![],
        })
        .flatten()
        .collect();
    paths
}

fn in_map(c: i16, r: i16, w: usize, h: usize) -> bool {
    c >= 0 && (c as usize) < w && r >= 0 && (r as usize) < h
}
