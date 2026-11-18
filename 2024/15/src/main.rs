use std::{
    env, fs,
    io::{stdin, Read},
    path::Path,
};

use itertools::Itertools;

#[derive(Debug, Clone)]
struct Map {
    f: Vec<Vec<char>>,
}

#[derive(Debug, Clone)]
struct Program {
    directions: Vec<char>,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let (mut map, program): (Map, Program) = data
        .split_once("\n\n")
        .map(|(m, p)| {
            (
                Map {
                    f: m.split("\n")
                        .map(|l| l.chars().collect::<Vec<char>>())
                        .collect(),
                },
                Program {
                    directions: p.split("\n").join("").chars().collect(),
                },
            )
        })
        .unwrap();

    // part1(&mut map.clone(), &program);

    map = widen_map(&mut map);
    print_map(&map);
    part2(&mut map.clone(), &program);
}

fn part2(map: &mut Map, program: &Program) {
    let mut pos = find_robot(map);
    program.directions.iter().for_each(|d| {
        pos = move_robot(pos, *d, map);
        // print_map(map);
        // println!("{}", d);
        // stdin().read(&mut [0; 1]).expect("Read stdin");
    });
    let sum = count_gps(&map);
    println!("Sum: {}", sum)
}

fn widen_map(map: &mut Map) -> Map {
    Map {
        f: map
            .f
            .iter()
            .map(|r| {
                r.iter()
                    .flat_map(|c| match c {
                        '.' => "..".chars(),
                        '#' => "##".chars(),
                        'O' => "[]".chars(),
                        '@' => "@.".chars(),
                        _ => panic!("Unknown field"),
                    })
                    .collect::<Vec<char>>()
            })
            .collect(),
    }
}

#[derive(Clone, Copy)]
enum Step {
    Pos,
    Neg,
}

fn part1(map: &mut Map, program: &Program) {
    let mut pos = find_robot(map);
    program.directions.iter().for_each(|d| {
        pos = move_robot(pos, *d, map);
        // print_map(map);
        // println!("{}", d);
        // stdin().read(&mut [0; 1]).expect("Read stdin");
    });
    let sum = count_gps(&map);
    println!("Sum: {}", sum)
}

fn count_gps(map: &Map) -> usize {
    let h = map.f.len();
    let w = map.f[0].len();
    let mut sum = 0;
    for r in 0..h {
        for c in 0..w {
            if map.f[r][c] == 'O' || map.f[r][c] == '[' {
                sum += c + r * 100;
            }
        }
    }
    sum
}

fn move_robot((x, y): (usize, usize), d: char, map: &mut Map) -> (usize, usize) {
    let (nx, ny) = next_pos(d, x, y);
    if map.f[ny][nx] == '#' {
        (x, y)
    } else if map.f[ny][nx] == '.' {
        map.f[y][x] = '.';
        map.f[ny][nx] = '@';
        (nx, ny)
    } else if map.f[ny][nx] == 'O' {
        let (mut px, mut py) = (nx, ny);
        loop {
            (px, py) = next_pos(d, px, py);
            if map.f[py][px] == '#' {
                return (x, y);
            }
            if map.f[py][px] == '.' {
                map.f[py][px] = 'O';
                map.f[ny][nx] = '@';
                map.f[y][x] = '.';
                return (nx, ny);
            }
        }
    } else if map.f[ny][nx] == '[' || map.f[ny][nx] == ']' {
        match d {
            '<' => {
                if can_move_horizontal(d, map, x, y) {
                    move_horizontal(map, x, y, Step::Neg);
                    (nx, ny)
                } else {
                    (x, y)
                }
            }
            '>' => {
                if can_move_horizontal(d, map, x, y) {
                    move_horizontal(map, x, y, Step::Pos);
                    (nx, ny)
                } else {
                    (x, y)
                }
            }
            '^' => {
                if can_move_vertical(d, map, x, y) {
                    move_vertical(map, x, y, Step::Neg);
                    (nx, ny)
                } else {
                    (x, y)
                }
            }
            'v' => {
                if can_move_vertical(d, map, x, y) {
                    move_vertical(map, x, y, Step::Pos);
                    (nx, ny)
                } else {
                    (x, y)
                }
            }
            _ => panic!("Illegal program"),
        }
    } else {
        panic!("Unknown obstacle {}", map.f[ny][nx]);
    }
}

fn can_move_horizontal(d: char, map: &Map, robot_x: usize, robot_y: usize) -> bool {
    let (mut px, mut py) = (robot_x, robot_y);
    loop {
        (px, py) = next_pos(d, px, py);
        if map.f[py][px] == '#' {
            return false;
        }
        if map.f[py][px] == '.' {
            return true;
        }
    }
}

fn can_move_vertical(d: char, map: &Map, px: usize, py: usize) -> bool {
    let (px, py) = next_pos(d, px, py);
    if map.f[py][px] == '#' {
        return false;
    }
    if map.f[py][px] == '.' {
        return true;
    }
    (map.f[py][px] == '['
        && can_move_vertical(d, map, px, py)
        && can_move_vertical(d, map, px + 1, py))
        || (map.f[py][px] == ']'
            && can_move_vertical(d, map, px, py)
            && can_move_vertical(d, map, px - 1, py))
}

fn move_vertical(map: &mut Map, robot_x: usize, robot_y: usize, step: Step) {
    let (px, mut py) = (robot_x, robot_y);
    let mut current = map.f[py][px];
    loop {
        if current == '.' {
            break;
        }
        py = apply_step(py, step);
        let tmp = map.f[py][px];
        map.f[py][px] = current;
        current = tmp;
        if current == '[' {
            move_vertical(map, px + 1, py, step);
        } else if current == ']' {
            move_vertical(map, px - 1, py, step);
        }
    }
    map.f[robot_y][robot_x] = '.';
}

fn apply_step(v: usize, step: Step) -> usize {
    match step {
        Step::Pos => v + 1,
        Step::Neg => v - 1,
    }
}

fn move_horizontal(map: &mut Map, robot_x: usize, robot_y: usize, step: Step) {
    let (mut px, py) = (robot_x, robot_y);
    let mut current = map.f[py][px];
    loop {
        if current == '.' {
            break;
        }
        px = apply_step(px, step);
        let tmp = map.f[py][px];
        map.f[py][px] = current;
        current = tmp;
    }
    map.f[robot_y][robot_x] = '.';
}

fn next_pos(d: char, x: usize, y: usize) -> (usize, usize) {
    let (nx, ny) = match d {
        '^' => (x, y - 1),
        '>' => (x + 1, y),
        'v' => (x, y + 1),
        '<' => (x - 1, y),
        _ => panic!("Illegal program"),
    };
    (nx, ny)
}

fn find_robot(map: &Map) -> (usize, usize) {
    let h = map.f.len();
    let w = map.f[0].len();
    for r in 0..h {
        for c in 0..w {
            if map.f[r][c] == '@' {
                return (c, r);
            }
        }
    }
    panic!("No robot")
}

fn print_map(map: &Map) {
    let h = map.f.len();
    let w = map.f[0].len();
    print!("{}", termion::clear::All);
    (0..h).for_each(|y| {
        (0..w).for_each(|x| {
            print!("{}", map.f[y][x]);
        });
        println!();
    });
}
