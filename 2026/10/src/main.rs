use std::{env, fs, io::stdin, path::Path};

use util::map::Map;

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Map<char>> = data
        .split("\n\n")
        .map(|blk| {
            let map: Vec<Vec<char>> = blk
                .split('\n')
                .filter(|l| !l.is_empty())
                .map(|l| l.chars().collect())
                .collect();
            Map::from(map)
        })
        .collect();

    let robots = ['1', '2', '3', '4', '5', '6'];
    let shelters = ['A', 'B', 'C', 'D', 'E', 'F'];

    for mut map in data {
        let mut idx = 0;
        while let Some(pos) = map.find_token('@') {
            map.replace_token(pos, robots[idx]);
            let Some(pos) = map.find_token('S') else {
                panic!("No shelter for robot");
            };
            map.replace_token(pos, shelters[idx]);
            idx += 1;
        }
        map.print_map(None);
        stdin().read_line(&mut String::new()).unwrap();
    }

    println!("## Part 1");
    //part1();

    println!("## Part 2");
    //part2();
}
