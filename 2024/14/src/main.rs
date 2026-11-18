use std::{collections::HashMap, env, fs, io::Read, path::Path};

use itertools::Itertools;

#[derive(Debug, Clone)]
struct Robot {
    pos: (i64, i64),
    vel: (i64, i64),
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Robot> = data
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(|l| l.split_once(' ').unwrap())
        .map(|(l, r)| {
            let (x, y) = l.strip_prefix("p=").unwrap().split_once(',').unwrap();
            let (vx, vy) = r.strip_prefix("v=").unwrap().split_once(',').unwrap();
            Robot {
                pos: (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()),
                vel: (vx.parse::<i64>().unwrap(), vy.parse::<i64>().unwrap()),
            }
        })
        .collect();

    // part1(&mut data.clone());
    part2(&mut data.clone())
}

fn part1(data: &mut Vec<Robot>) {
    let w = 11;
    let h = 7;
    let w = 101;
    let h = 103;

    print_map(data, w, h);
    (0..100).for_each(|_| {
        data.iter_mut().for_each(|r| move_robot(r, w, h));
    });
    let _ = std::io::stdin().read(&mut [0; 1]);
    print_map(data, w, h);

    let pos_map = pos_map(data);
    println!("{}", safety_factor(&pos_map, w, h));
}

fn part2(data: &mut Vec<Robot>) {
    let w = 101;
    let h = 103;

    let mut count = 0;
    loop {
        data.iter_mut().for_each(|r| move_robot(r, w, h));
        count += 1;
        let pos_map = pos_map(data);
        if check_tree(&pos_map, 10) {
            print_map(data, w, h);
            println!("{}", count);
            let _ = std::io::stdin().read(&mut [0; 1]);
        }
    }
}

fn check_tree(pos_map: &HashMap<(i64, i64), u32>, depth: u32) -> bool {
    pos_map
        .iter()
        .find(|((x, y), _)| has_diagonal(pos_map, (*x, *y), 1, depth - 1))
        .is_some()
}

fn has_diagonal(
    pos_map: &HashMap<(i64, i64), u32>,
    (x, y): (i64, i64),
    offset: i64,
    depth: u32,
) -> bool {
    if pos_map.get(&(x - offset, y + offset)).is_some()
        && pos_map.get(&(x + offset, y + offset)).is_some()
    {
        if depth == 0 {
            true
        } else {
            has_diagonal(pos_map, (x, y), offset + 1, depth - 1)
        }
    } else {
        false
    }
}

fn safety_factor(pos_map: &HashMap<(i64, i64), u32>, w: usize, h: usize) -> u32 {
    count_square(0, h / 2, 0, w / 2, &pos_map)
        * count_square(h / 2 + 1, h, 0, w / 2, &pos_map)
        * count_square(0, h / 2, w / 2 + 1, w, &pos_map)
        * count_square(h / 2 + 1, h, w / 2 + 1, w, &pos_map)
}

fn count_square(
    start_row: usize,
    end_row: usize,
    start_col: usize,
    end_col: usize,
    pos_map: &HashMap<(i64, i64), u32>,
) -> u32 {
    (start_row..end_row)
        .map(|y| {
            (start_col..end_col)
                .map(|x| *pos_map.get(&(x as i64, y as i64)).unwrap_or(&0))
                .sum::<u32>()
        })
        .sum::<u32>()
}

fn modulus(v: i64, m: i64) -> i64 {
    ((v % m) + m) % m
}

fn move_robot(robot: &mut Robot, w: usize, h: usize) {
    robot.pos = (
        modulus(robot.pos.0 + robot.vel.0, w as i64),
        modulus(robot.pos.1 + robot.vel.1, h as i64),
    );
}

fn pos_map(data: &mut [Robot]) -> HashMap<(i64, i64), u32> {
    let pos_map = data.iter().fold(HashMap::new(), |mut acc, r| {
        acc.entry(r.pos).and_modify(|e| *e += 1u32).or_insert(1u32);
        acc
    });
    pos_map
}

fn print_map(data: &mut [Robot], w: usize, h: usize) {
    let pos_map = pos_map(data);
    print!("{}", termion::clear::All);
    (0..h).for_each(|y| {
        (0..w).for_each(|x| {
            let l = pos_map
                .get(&(x as i64, y as i64))
                .map(|d| d.to_string())
                .unwrap_or(".".to_string());
            print!("{}", l);
            //            print!("{}{}", termion::cursor::Goto(1 + x as u16, 1 + y as u16), l)
        });
        println!();
    });
}
