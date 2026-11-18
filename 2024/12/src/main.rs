use std::io::Read;
use std::{collections::HashMap, env, fs, path::Path};

#[derive(Debug, Clone)]
struct Plot {
    plant: char,
    visited: bool,
    perimeter_pos: u8,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<Vec<Plot>> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.chars()
                .map(|c| Plot {
                    plant: c,
                    visited: false,
                    perimeter_pos: 0,
                })
                .collect::<Vec<Plot>>()
        })
        .collect();

    // print!("{}", termion::clear::All);
    let areas = part1(&mut data.clone());

    part2(areas, &data);
}

fn part1(data: &mut Vec<Vec<Plot>>) -> Vec<Vec<(usize, usize, u8)>> {
    let mut areas: Vec<Vec<(usize, usize, u8)>> = vec![];
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            let mut area = vec![];
            collect_area(data, c, r, &mut area);
            if area.len() > 0 {
                areas.push(area);
            }
        }
    }
    // areas.iter_mut().for_each(|area| {
    //     let mut stdin = std::io::stdin();
    //     print_area(&area);
    //     let _ = stdin.read(&mut [0u8]).unwrap();

    //     for i in 0..area.len() {
    //         let (c, r, mut p) = area[i];
    //         for j in 0..area.len() {
    //             let (c2, r2, p2) = area[j];
    //             if c2 == c && r2 == r {
    //                 continue;
    //             }
    //             if c2.abs_diff(c) == 1 && r == r2 {
    //                 // println!("c {} r {} c2 {} p{}", c, r, c2, p);
    //                 if p & 1 != 0 && p2 & 1 != 0 {
    //                     p ^= 1;
    //                 }
    //                 if p & 4 != 0 && p2 & 4 != 0 {
    //                     p ^= 4;
    //                 }
    //                 // println!("c {} r {} c2 {} p{}", c, r, c2, p);
    //             }
    //             if r2.abs_diff(r) == 1 && c == c2 {
    //                 // println!("c {} r {} r2 {} p{}", c, r, r2, p);
    //                 if p & 2 != 0 && p2 & 2 != 0 {
    //                     p ^= 2;
    //                 }
    //                 if p & 8 != 0 && p2 & 8 != 0 {
    //                     p ^= 8;
    //                 }
    //                 // println!("c {} r {} r2 {} p{}", c, r, r2, p);
    //             }
    //         }
    //         area[i] = (c, r, p);
    //         // let _ = stdin.read(&mut [0u8]).unwrap();
    //         print_area(area);
    //     }
    //     // let _ = stdin.read(&mut [0u8]).unwrap();
    //     print_area(area);
    // });

    // dbg!(&areas);
    println!(
        "Cost {}",
        areas
            .iter()
            .map(|plots| plots.len()
                * plots
                    .iter()
                    .map(|(_, _, perimeter_pos)| {
                        ((perimeter_pos & 1)
                            + ((perimeter_pos & 2) >> 1)
                            + ((perimeter_pos & 4) >> 2)
                            + ((perimeter_pos & 8) >> 3)) as usize
                    })
                    .sum::<usize>())
            .sum::<usize>(),
    );
    areas
}

fn print_area(area: &Vec<(usize, usize, u8)>) {
    area.iter().for_each(|(c, r, p)| {
        print!(
            "{}{}",
            termion::cursor::Goto(100 + (*c as u16) * 4, 2 + *r as u16),
            p
        );
    });
    println!("{}", termion::cursor::Goto(1, 20));
}

const DIRS: [(i16, i16, u8); 4] = [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)];

fn collect_area(
    data: &mut [Vec<Plot>],
    c: usize,
    r: usize,
    collector: &mut Vec<(usize, usize, u8)>,
) {
    if data[r][c].visited {
        return;
    }
    let w = data[r as usize].len();
    let h = data.len();

    data[r][c].visited = true;
    DIRS.iter().for_each(|d| {
        let nc = c as i16;
        let nr = r as i16;
        if !in_map(nc + d.0, nr + d.1, w, h) {
            data[r][c].perimeter_pos |= d.2;
        } else if data[r][c].plant == data[(nr + d.1) as usize][(nc + d.0) as usize].plant {
            if !data[(nr + d.1) as usize][(nc + d.0) as usize].visited {
                collect_area(data, (nc + d.0) as usize, (nr + d.1) as usize, collector);
            }
        } else {
            data[r][c].perimeter_pos |= d.2;
        }
    });
    collector.push((c, r, data[r][c].perimeter_pos));
}

fn in_map(c: i16, r: i16, w: usize, h: usize) -> bool {
    c >= 0 && (c as usize) < w && r >= 0 && (r as usize) < h
}

fn part2(areas: Vec<Vec<(usize, usize, u8)>>, data: &Vec<Vec<Plot>>) {
    let sum = areas
        .iter()
        .map(|area| {
            area.iter()
                .map(|(c, r, p)| ((*c, *r), *p))
                .collect::<HashMap<(usize, usize), u8>>()
        })
        .map(|area| {
            let mut sides = 0;
            for r in 0..data.len() {
                let mut gap_top = false;
                let mut gap_bottom = false;
                for c in 0..data[0].len() {
                    if area.get(&(c, r)).is_none() {
                        gap_top = false;
                        gap_bottom = false;
                        continue;
                    }
                    if area.get(&(c, r - 1)).is_none() {
                        if !gap_top {
                            sides += 1;
                        }
                        gap_top = true;
                    } else {
                        gap_top = false;
                    }
                    if area.get(&(c, r + 1)).is_none() {
                        if !gap_bottom {
                            sides += 1;
                        }
                        gap_bottom = true;
                    } else {
                        gap_bottom = false;
                    }
                }
            }
            for c in 0..data[0].len() {
                let mut gap_left = false;
                let mut gap_right = false;
                for r in 0..data.len() {
                    if area.get(&(c, r)).is_none() {
                        gap_left = false;
                        gap_right = false;
                        continue;
                    }
                    if area.get(&(c - 1, r)).is_none() {
                        if !gap_left {
                            sides += 1;
                        }
                        gap_left = true
                    } else {
                        gap_left = false;
                    }
                    if area.get(&(c + 1, r)).is_none() {
                        if !gap_right {
                            sides += 1;
                        }
                        gap_right = true
                    } else {
                        gap_right = false;
                    }
                }
            }
            let (pos, _) = area.iter().next().unwrap();
            if data[pos.1][pos.0].plant == 'J' {
                dbg!(&area, sides);
            }
            // println!();
            sides as usize * area.len()
        })
        .sum::<usize>();

    println!("{}", sum);
}
