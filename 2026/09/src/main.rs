use std::{env, fs, io::stdin, path::Path};

use util::{compass::Compass, map::Map};

#[derive(Debug, PartialEq)]
enum Tile {
    Horizontal,
    Vertical,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Damaged,
    Blocked,
}

impl Tile {
    fn as_char(&self) -> char {
        match self {
            Tile::Horizontal => '─',
            Tile::Vertical => '│',
            Tile::TopLeft => '┌',
            Tile::TopRight => '┐',
            Tile::BottomLeft => '└',
            Tile::BottomRight => '┘',
            Tile::Damaged => '▫',
            Tile::Blocked => '▓',
        }
    }

    pub fn as_bitmask(&self) -> u8 {
        match self {
            Tile::Horizontal => Compass::E.bit() | Compass::W.bit(),
            Tile::Vertical => Compass::N.bit() | Compass::S.bit(),
            Tile::TopLeft => Compass::E.bit() | Compass::S.bit(),
            Tile::TopRight => Compass::W.bit() | Compass::S.bit(),
            Tile::BottomLeft => Compass::E.bit() | Compass::N.bit(),
            Tile::BottomRight => Compass::W.bit() | Compass::N.bit(),
            _ => 0,
        }
    }
}

impl TryFrom<u8> for Tile {
    type Error = ();

    fn try_from(mask: u8) -> Result<Self, Self::Error> {
        [
            Tile::Horizontal,
            Tile::Vertical,
            Tile::TopLeft,
            Tile::TopRight,
            Tile::BottomLeft,
            Tile::BottomRight,
        ]
        .into_iter()
        .find(|tile| tile.as_bitmask() == mask)
        .ok_or(())
    }
}

trait CharExt {
    fn as_tile(&self) -> Tile;
}

impl CharExt for char {
    fn as_tile(&self) -> Tile {
        match self {
            '─' => Tile::Horizontal,
            '│' => Tile::Vertical,
            '┌' => Tile::TopLeft,
            '┐' => Tile::TopRight,
            '└' => Tile::BottomLeft,
            '┘' => Tile::BottomRight,
            '▫' => Tile::Damaged,
            '▓' => Tile::Blocked,
            _ => panic!("Failed to convert {}", self),
        }
    }
}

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
        .map(|l| l.trim())
        .map(|l| l.chars().map(convert).collect::<Vec<char>>())
        .collect();
    let data = Map::from(data);

    println!("## Part 1");
    let map = part1(&data);

    println!("## Part 2");
    part2(map);
}

fn part1(map: &Map<char>) -> Map<char> {
    let dirs = [Compass::W, Compass::N, Compass::E, Compass::S];
    let mut map = map.clone();
    loop {
        let mut changes = false;
        for y in 0..map.height() {
            for x in 0..map.width() {
                let Some(current) = map.token((x, y)) else {
                    continue;
                };
                if current.as_tile() != Tile::Damaged {
                    continue;
                }

                let mut required_mask = 0b0000;
                let mut possible_mask = 0b1111;
                for d in dirs {
                    let offset = d.offset();
                    let x = x as isize + offset.0;
                    let y = y as isize + offset.1;
                    if x < 0 || x as usize >= map.width() || y < 0 || y as usize >= map.height() {
                        possible_mask ^= d.bit();
                        continue;
                    }
                    let Some(neighbour) = map.token((x as usize, y as usize)) else {
                        panic!("No token at {},{}", x, y);
                    };
                    if neighbour.as_tile() == Tile::Damaged {
                        continue;
                    }
                    let neighbour_mask = neighbour.as_tile().as_bitmask();

                    if neighbour.as_tile() != Tile::Blocked
                        && neighbour_mask & d.inverted().bit() != 0
                    {
                        // matching a connection => set as required
                        required_mask |= d.bit();
                    } else {
                        // impossible connection => remove
                        possible_mask &= !d.bit();
                    }
                }

                let mask = if required_mask.count_ones() == 2 {
                    // at least two existing connectors have been found
                    Some(required_mask)
                } else if possible_mask.count_ones() == 2 {
                    // else try to use the potential candidates
                    Some(possible_mask)
                } else {
                    None
                };

                if let Some(mask) = mask
                    && let Ok(tile) = Tile::try_from(mask)
                {
                    map.replace_token((x, y), tile.as_char());
                    changes = true;
                }
            }
        }
        if !changes {
            break;
        }
    }
    map.print_map(None);

    let mut calc_time = 0;
    for y in 0..map.height() {
        for x in 0..map.width() {
            let Some(trace) = map.token((x as usize, y as usize)) else {
                panic!("No token at {},{}", x, y);
            };
            calc_time += (1 + x * 1000 + y)
                * match trace.as_tile() {
                    Tile::Horizontal => 3,
                    Tile::Vertical => 2,
                    Tile::TopLeft => 5,
                    Tile::TopRight => 7,
                    Tile::BottomLeft => 11,
                    Tile::BottomRight => 13,
                    _ => 0,
                };
        }
    }
    println!("Calc time: {}", calc_time);
    map
}

fn convert(c: char) -> char {
    match c {
        '-' => '─',
        '|' => '│',
        'F' => '┌',
        '7' => '┐',
        'L' => '└',
        'J' => '┘',
        '.' => '▫',
        '#' => '▓',
        _ => panic!("Failed to convert {}", c),
    }
}

fn part2(mut map: Map<char>) -> Map<char> {
    map
}
