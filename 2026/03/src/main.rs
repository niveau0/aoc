#[cfg(debug_assertions)]
use std::{
    collections::HashSet,
    io::{Read, stdin},
};

use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: util::Map<char> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
        .into();
    let data = data.with_wall('#').with_marker('O');

    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

fn part1(map: &util::Map<char>) {
    let mut count = 0;
    for y in 0..map.height() {
        for x in 0..map.width() {
            if map.is_wall((x, y)) {
                count += search_square(map, x, y);
            }
        }
    }
    println!("Squares: {}", count);
}

fn part2(map: &util::Map<char>) {
    let mut count = 0;
    for y in 0..map.height() {
        for x in 0..map.width() {
            if map.is_wall((x, y)) {
                count += search_square_with_rotated(map, x, y);
            }
        }
    }
    println!("Squares: {}", count);
}

fn search_square(map: &util::Map<char>, sx: usize, sy: usize) -> usize {
    let mut count = 0;
    for x in sx + 1..map.width() {
        let d = x - sx;
        if map.is_inside((sx + d, sy))
            && map.is_inside((sx, sy + d))
            && map.is_inside((sx + d, sy + d))
            && map.is_wall((sx + d, sy))
            && map.is_wall((sx, sy + d))
            && map.is_wall((sx + d, sy + d))
        {
            count += 1;
        }
    }
    count
}

fn search_square_with_rotated(map: &util::Map<char>, sx: usize, sy: usize) -> usize {
    let mut count = 0;
    for x in sx + 1..map.width() {
        let dx = x - sx;
        for y in sy..map.height() {
            let dy = y - sy;
            let top_right = (sx + dx, sy + dy);
            let bot_right = (top_right.0 - dy, top_right.1 + dx);
            let bot_left = (bot_right.0 - dx, bot_right.1 - dy);
            if map.is_inside(top_right)
                && map.is_inside(bot_left)
                && map.is_inside(bot_right)
                && map.is_wall(top_right)
                && map.is_wall(bot_left)
                && map.is_wall(bot_right)
            {
                count += 1;
                #[cfg(debug_assertions)]
                {
                    let mut set = HashSet::new();
                    set.insert((sx, sy));
                    set.insert(top_right);
                    set.insert(bot_left);
                    set.insert(bot_right);
                    map.print_map(Some(&set));
                    dbg!(sx, sy, x, y);
                    let buf = &mut [0; 1];
                    stdin().read(buf);
                }
            }
        }
    }
    count
}
