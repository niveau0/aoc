use std::{env, fs, path::Path};

use itertools::Itertools;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Mem {
    free: bool,
    id: u64,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let mut free = false;
    let mut id = 0;
    let mem: Vec<Mem> = data
        .chars()
        .filter(|c| *c as u8 >= 48)
        .map(|c| c as u8 - b'0')
        .flat_map(|d| {
            let m = (0..d).map(|_| Mem { free, id }).collect::<Vec<Mem>>();
            free = !free;
            if !free {
                id += 1;
            }
            m
        })
        .collect();

    part1(&mem);
    part2(&mem);
}

fn part1(mem: &[Mem]) {
    let mut ordered: Vec<Mem> = mem.to_owned().clone();

    for i in (0..mem.len()).rev() {
        if mem[i].free {
            continue;
        }
        let Some((freepos, _)) = ordered.iter().find_position(|om| om.free) else {
            continue;
        };
        if i <= freepos {
            continue;
        }
        let t = ordered[freepos].clone();
        ordered[freepos] = mem[i].clone();
        ordered[i] = t;
    }

    let sum = ordered
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.free)
        .map(|(i, m)| (i as u64 * m.id) as u64)
        .sum::<u64>();
    println!("{}", sum)
}

fn part2(mem: &[Mem]) {
    let mut ordered: Vec<Mem> = mem.to_owned().clone();

    let mut collection = vec![];
    for i in (0..mem.len()).rev() {
        if mem[i].free {
            try_move(collection, mem, &mut ordered);
            collection = vec![];
            continue;
        }
        if !collection.is_empty() && mem[i].id != mem[i + 1].id {
            try_move(collection, mem, &mut ordered);
            collection = vec![i];
            continue;
        }
        collection.push(i);
    }

    let sum = ordered
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.free)
        .map(|(i, m)| (i as u64 * m.id) as u64)
        .sum::<u64>();
    println!("{}", sum)
}

fn try_move(collection: Vec<usize>, mem: &[Mem], ordered: &mut Vec<Mem>) {
    if collection.is_empty() {
        return;
    }
    let mut free_start = None;
    let mut free_len = 0;
    for oi in 0..ordered.len() {
        if oi + collection.len() >= ordered.len() {
            free_start = None;
            break;
        }
        if ordered[oi].free && oi < collection[0] {
            if free_start.is_none() {
                free_start = Some(oi);
            }
            free_len += 1
        } else {
            free_len = 0;
            free_start = None;
        }
        if free_len == collection.len() {
            break;
        }
    }
    if let Some(free_start) = free_start {
        for idx in 0..free_len {
            let t = ordered[free_start + idx].clone();
            ordered[free_start + idx] = mem[collection[idx]].clone();
            ordered[collection[idx]] = t;
        }
    }
}
