use std::{collections::HashMap, env, fs, path::Path};
use std::collections::HashSet;

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Vec<char>> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect();

    print!("{}", termion::clear::All);
    part1(&mut data.clone());

    part2(&mut data.clone());
    println!("{}", termion::cursor::Goto(1, 40));
}

fn part1(data: &mut Vec<Vec<char>>) {
    let Some((mut guard_pos, mut direction)) = find_guard(data) else {
        panic!("No guard");
    };
    loop {
        let next_pos = step(&guard_pos, direction);

        if !is_valid_position(&next_pos, data) {
            break;
        }
        if is_obstacle_position(&next_pos, data) {
            direction = turn_guard_clockwise(direction);
        } else {
            data[guard_pos.1 as usize][guard_pos.0 as usize] = 'X';
            guard_pos = next_pos;
            data[guard_pos.1 as usize][guard_pos.0 as usize] = direction;
        }
        // print_map(data, 100);
    }
    println!(
        "{}Visited {}",
        termion::cursor::Goto(1, 1),
        count_visited(data)
    );
}

fn part2(data: &mut Vec<Vec<char>>) {
    let Some((mut guard_pos, mut direction)) = find_guard(data) else {
        panic!("No guard");
    };
    let orig_start = guard_pos.clone();
    let orig_direction = direction;
    let mut obstacles = HashSet::<Pos>::new();
    loop {
        let next_pos = step(&guard_pos, direction);

        if !is_valid_position(&next_pos, data) {
            break;
        }
        if is_obstacle_position(&next_pos, data) {
            direction = turn_guard_clockwise(direction);
        } else {
            if is_loop_target(&mut data.clone(), orig_direction, &orig_start, &next_pos) {
                obstacles.insert(next_pos.clone());
            }
            guard_pos = next_pos;
            data[guard_pos.1 as usize][guard_pos.0 as usize] = direction;
        }
    }
    println!("{}Loops {}", termion::cursor::Goto(1, 2), obstacles.len());
}

fn is_loop_target(data: &mut [Vec<char>], orig_direction: char, orig_start: &Pos, next_pos: &Pos) -> bool {
    if *next_pos == *orig_start {
        return false;
    }
    data[next_pos.1 as usize][next_pos.0 as usize] = 'O';

    let mut direction = orig_direction;
    let mut guard_pos = orig_start.clone();
    let mut visited: HashMap<Pos, Vec<char>> = HashMap::new();
    visited
        .entry(guard_pos.clone())
        .and_modify(|v| v.push(direction))
        .or_insert(vec![direction]);

    loop {
        let next_pos = step(&guard_pos, direction);
        if !is_valid_position(&next_pos, data) {
            return false;
        }
        if is_obstacle_position(&next_pos, data) {
            direction = turn_guard_clockwise(direction);
            visited
                .entry(guard_pos.clone())
                .and_modify(|v| v.push(direction))
                .or_insert(vec![direction]);
        } else {
            if let Some(v) = visited.get(&next_pos) {
                if v.contains(&direction) {
                    // print_map(data, 150);
                    return true;
                }
            }
            guard_pos = next_pos.clone();
            data[guard_pos.1 as usize][guard_pos.0 as usize] = direction;
            visited
                .entry(guard_pos.clone())
                .and_modify(|v| v.push(direction))
                .or_insert(vec![direction]);
        }
    }
}

fn count_visited(data: &[Vec<char>]) -> u64 {
    let mut count = 1;
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            if data[r][c] == 'X' {
                count += 1;
            }
        }
    }
    count
}

fn print_map(data: &[Vec<char>], indent: u16) {
    for r in 0..data.len() {
        //print!("{}", termion::cursor::Goto(indent, r as u16 + 1));
        for c in 0..data[r].len() {
            print!("{}", data[r][c]);
        }
        println!()
    }
    println!();
}

fn turn_guard_clockwise(direction: char) -> char {
    match direction {
        '>' => 'v',
        '<' => '^',
        '^' => '>',
        'v' => '<',
        _ => panic!("Bad guard"),
    }
}

fn is_obstacle_position(pos: &Pos, data: &[Vec<char>]) -> bool {
    data[pos.1 as usize][pos.0 as usize] == '#' ||
    data[pos.1 as usize][pos.0 as usize] == 'O'
}

fn is_valid_position(next_pos: &Pos, data: &[Vec<char>]) -> bool {
    next_pos.0 >= 0
        && (next_pos.0 as usize) < data.len()
        && next_pos.1 >= 0
        && (next_pos.1 as usize) < data[0].len()
}

fn find_guard(data: &mut Vec<Vec<char>>) -> Option<(Pos, char)> {
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            let l = data[r][c];
            if l != '#' && l != '.' {
                return Some((Pos(c as i16, r as i16), l));
            }
        }
    }
    None
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Pos(i16, i16);

fn step(guard_pos: &Pos, direction: char) -> Pos {
    match direction {
        '>' => Pos(guard_pos.0 + 1, guard_pos.1),
        '<' => Pos(guard_pos.0 - 1, guard_pos.1),
        '^' => Pos(guard_pos.0, guard_pos.1 - 1),
        'v' => Pos(guard_pos.0, guard_pos.1 + 1),
        _ => panic!("Bad guard"),
    }
}
