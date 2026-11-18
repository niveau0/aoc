use std::collections::{HashMap, HashSet};
use std::{env, fs, path::Path};
use util::{Compass, Map};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let map = Map::new(
        data.split("\n")
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().collect::<Vec<char>>())
            .collect(),
        '#',
        'E',
    );

    part2(part1(&mut map.clone()));
}

#[derive(PartialEq, Debug, Clone)]
struct Reindeer {
    pos: (usize, usize),
    dir: Compass,
    sleeping: bool,
    path: HashSet<(usize, usize)>,
    rotations: usize,
}

impl Reindeer {
    fn new(start: (usize, usize), dir: Compass) -> Reindeer {
        Reindeer {
            pos: start,
            dir,
            sleeping: false,
            path: HashSet::new(),
            rotations: 0,
        }
    }

    fn visited(&self, pos: (usize, usize)) -> bool {
        self.path.contains(&pos)
    }

    fn sleep(&mut self) {
        self.sleeping = true;
    }

    fn is_sleeping(&self) -> bool {
        self.sleeping
    }

    fn path(&self) -> &HashSet<(usize, usize)> {
        &self.path
    }

    fn dir(&self) -> Compass {
        self.dir
    }

    fn rotate(&mut self, dir: Compass) {
        self.rotations += 1;
        self.dir = dir;
    }
    fn step(&mut self) {
        self.pos = self.next_pos(self.dir);
        self.path.insert(self.pos);
    }

    fn next_pos(&self, dir: Compass) -> (usize, usize) {
        match dir {
            Compass::N => (self.pos.0, self.pos.1 - 1),
            Compass::E => (self.pos.0 + 1, self.pos.1),
            Compass::S => (self.pos.0, self.pos.1 + 1),
            Compass::W => (self.pos.0 - 1, self.pos.1),
        }
    }

    fn score(&self) -> usize {
        self.path.len() + self.rotations * 1000
    }
}

fn part1(map: &mut Map<char>) -> Vec<Reindeer> {
    let start = map.find_token('S');
    let mut keep = vec![Reindeer::new(start, Compass::E)];

    let mut field_score = HashMap::<(usize, usize), usize>::new();
    loop {
        let deers = keep.clone();
        keep = vec![];
        for deer in deers.into_iter() {
            if deer.is_sleeping() {
                keep.push(deer);
                continue;
            }
            for d in [Compass::N, Compass::E, Compass::S, Compass::W] {
                if d == deer.dir().inverted() {
                    continue;
                }
                let next = deer.next_pos(d);
                if map.is_wall(next) {
                    continue;
                }
                if deer.visited(next) {
                    continue;
                }
                let mut clone_deer = deer.clone();
                if d != deer.dir() {
                    clone_deer.rotate(d);
                }
                clone_deer.step();
                if map.is_goal(next) {
                    clone_deer.sleep();
                }
                if let Some(current_score) = field_score.get(&next) {
                    let score = clone_deer.score();
                    if score - 1001 < *current_score {
                        field_score.insert(next, score);
                        keep.push(clone_deer);
                    }
                } else {
                    field_score.insert(next, clone_deer.score());
                    keep.push(clone_deer);
                }
            }
        }
        if keep.iter().all(|d| d.is_sleeping()) {
            break;
        }
    }

    let mut marker_map = HashSet::new();
    keep.iter().for_each(|d| marker_map.extend(d.path()));
    map.print_map((&'O', &marker_map));
    println!(
        "Best score: {}",
        keep.iter().map(|r| r.score()).min().unwrap()
    );
    keep
}

fn part2(successful_reindeers: Vec<Reindeer>) {
    let best_score = successful_reindeers
        .iter()
        .map(|r| r.score())
        .min()
        .unwrap();

    let best_reindeers: Vec<&Reindeer> = successful_reindeers
        .iter()
        .filter(|r| r.score() == best_score)
        .collect();

    let mut best_places = HashSet::<(usize, usize)>::new();
    best_reindeers
        .iter()
        .for_each(|r| best_places.extend(r.path()));

    println!("Places: {}", best_places.len() + 1);
}
