use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::Path,
};

use itertools::Itertools;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Pos(i16, i16);

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let map: Vec<Vec<char>> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect();

    let mut data: HashMap<char, Vec<Pos>> = HashMap::new();
    for r in 0..map.len() {
        for c in 0..map[r].len() {
            if map[r][c] != '.' {
                data.entry(map[r][c])
                    .and_modify(|v| v.push(Pos(c as i16, r as i16)))
                    .or_insert(vec![Pos(c as i16, r as i16)]);
            }
        }
    }

    part1(&data.clone(), &map);

    part2(&data.clone(), &map);
}

fn part1(data: &HashMap<char, Vec<Pos>>, map: &Vec<Vec<char>>) {
    let antinodes = find_antinodes(map, data, false);
    println!("{}", antinodes.len())
}

fn part2(data: &HashMap<char, Vec<Pos>>, map: &Vec<Vec<char>>) {
    let mut antinodes = find_antinodes(map, data, true);
    data.iter().for_each(|(_, v)| antinodes.extend(v.clone()));
    println!("{}", antinodes.len())
}

fn find_antinodes(
    map: &Vec<Vec<char>>,
    data: &HashMap<char, Vec<Pos>>,
    extend: bool,
) -> HashSet<Pos> {
    let h = map.len();
    let w = map[0].len();
    let antinodes: HashSet<Pos> = data
        .iter()
        .map(|(k, v)| {
            v.iter()
                .permutations(2)
                .map(|perm| {
                    let dx = perm[0].0 - perm[1].0;
                    let dy = perm[0].1 - perm[1].1;
                    (dx, dy, Pos(perm[0].0 + dx, perm[0].1 + dy))
                })
                .flat_map(|(dx, dy, pos)| {
                    let mut e: Vec<Pos> = vec![pos.clone()];
                    if extend {
                        let mut p = Pos(pos.0 + dx, pos.1 + dy);
                        while is_inside(&p, w, h) {
                            e.push(p.clone());
                            dbg!(&p);
                            p = Pos(p.0 + dx, p.1 + dy);
                        }
                    }
                    e
                })
                .filter(|pos| is_inside(pos, w, h))
                .collect::<Vec<Pos>>()
        })
        .flatten()
        .collect();
    print_map(&map, &antinodes);
    antinodes
}

fn is_inside(pos: &Pos, w: usize, h: usize) -> bool {
    pos.0 >= 0 && pos.1 >= 0 && (pos.0 as usize) < w && (pos.1 as usize) < h
}

fn print_map(data: &[Vec<char>], antinodes: &HashSet<Pos>) {
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            print!(
                "{}",
                if data[r][c] == '.' && antinodes.contains(&Pos(c as i16, r as i16)) {
                    '#'
                } else {
                    data[r][c]
                }
            );
        }
        println!()
    }
    println!();
}
