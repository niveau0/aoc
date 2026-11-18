use std::{env, fs, path::Path};
use util::Map;

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let coords = data
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.split_once(',')
                .map(|(l, r)| (l.parse::<usize>().unwrap(), r.parse::<usize>().unwrap()))
                .unwrap()
        })
        .collect::<Vec<(usize, usize)>>();

    // test case
    // let map = Map::new(vec![vec!['.'; 7]; 7], '#', ' ');
    // part1(coords.clone(), map.clone(), 12);

    // puzzle case
    let map = Map::new(vec![vec!['.'; 71]; 71], '#', ' ');
    part1(coords.clone(), map.clone(), 1024);

    part2(coords.clone(), map.clone(), 1024);
}

fn part1(coords: Vec<(usize, usize)>, mut map: Map<char>, bytes: usize) {
    coords.iter().take(bytes).for_each(|pos| map.insert_wall(pos));

    let start = (0, 0);
    let end = (map.width() - 1, map.height() - 1);

    let Some(path) = map.find_best_path(start, end) else {
        println!("No path found");
        return;
    };
    map.print_map((&'O', &path.iter().cloned().collect()));
    println!("Steps {}", path.len() - 1);
}

fn part2(coords: Vec<(usize, usize)>, mut map: Map<char>, bytes: usize) {
    coords.iter().take(bytes).for_each(|pos| map.insert_wall(pos));

    let start = (0, 0);
    let end = (map.width() - 1, map.height() - 1);

    for pos in coords.iter().skip(bytes) {
        map.insert_wall(pos);
        let Some(_path) = map.find_best_path(start, end) else {
            println!("Obstacle at {:?}", pos);
            break;
        };
    };
}
