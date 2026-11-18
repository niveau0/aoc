use std::{
    collections::HashMap,
    env, fs,
    io::{self},
    path::Path,
    time::Instant,
};

fn main() {
    let start = Instant::now();
    let map = parse();
    let dur = start.elapsed();
    println!("Parse total: {:?}", dur);

    let start = Instant::now();
    task1(map.clone());
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);

    let start = Instant::now();
    task2(map);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);
}

fn parse() -> Vec<Vec<char>> {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");

    let data = data.trim().split('\n').filter(|l| !l.is_empty());
    data.map(|l| {
        l.split("")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().next().unwrap())
            .collect::<Vec<char>>()
    })
    .collect()
}

fn task1(mut map: Vec<Vec<char>>) {
    let mut used_splitters = 0;
    for ri in 0..map.len().saturating_sub(1) {
        for ci in 0..map[ri].len() {
            if map[ri][ci] != 'S' && map[ri][ci] != '|' {
                continue;
            }
            let ri_n = ri + 1;
            if map[ri_n][ci] == '^' {
                if ci > 0 {
                    map[ri_n][ci - 1] = '|';
                }
                if ci < map[ri].len().saturating_sub(1) {
                    map[ri_n][ci + 1] = '|';
                }
                used_splitters += 1;
            } else {
                map[ri_n][ci] = '|';
            }
        }
    }
    println!("Part1: {used_splitters}");
}

fn task2(mut map: Vec<Vec<char>>) {
    let mut cache = HashMap::new();
    let timelines = walk(&mut map, 0, 0, &mut cache);
    println!("Part2: {timelines}");
}

fn walk(
    map: &mut Vec<Vec<char>>,
    ri: usize,
    ci_start: usize,
    cache: &mut HashMap<(usize, usize), usize>,
) -> usize {
    // wait_and_print(map);
    if ri >= map.len().saturating_sub(1) {
        return 1;
    }
    let mut timelines = 0;
    for ci in ci_start..map[ri].len() {
        if map[ri][ci] != 'S' && map[ri][ci] != '|' {
            continue;
        }
        let ri_n = ri + 1;
        if map[ri_n][ci] == '^' {
            if ci > 0 {
                map[ri_n][ci - 1] = '|';
                timelines += if cache.contains_key(&(ri_n, ci - 1)) {
                    *cache.get(&(ri_n, ci - 1)).unwrap()
                } else {
                    walk(map, ri_n, ci - 1, cache)
                };
                map[ri_n][ci - 1] = '.';
            }
            if ci < map[ri].len().saturating_sub(1) {
                map[ri_n][ci + 1] = '|';
                timelines += if cache.contains_key(&(ri_n, ci + 1)) {
                    *cache.get(&(ri_n, ci + 1)).unwrap()
                } else {
                    walk(map, ri_n, ci + 1, cache)
                };
                map[ri_n][ci + 1] = '.';
            }
        } else {
            map[ri_n][ci] = '|';
            timelines += walk(map, ri_n, ci, cache);
            map[ri_n][ci] = '.';
        }
    }
    cache.insert((ri, ci_start), timelines);
    timelines
}

#[allow(dead_code)]
fn wait_and_print(map: &mut [Vec<char>]) {
    let mut _line = String::new();
    io::stdin().read_line(&mut _line).unwrap();
    map.iter().for_each(|r| {
        r.iter().for_each(|c| print!("{}", c));
        println!();
    });
}
