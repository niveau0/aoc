use std::{env, fs, path::Path};

struct Dial {
    pos: i32,
    turns: Vec<(char, usize)>,
    zeros: usize,
    passed_zeros: usize,
}
impl Dial {
    fn new(start: usize) -> Self {
        Self {
            pos: start as i32,
            turns: Vec::new(),
            zeros: 0,
            passed_zeros: 0,
        }
    }

    fn turn(&mut self, s: &str) {
        // 0 -> 1..99 => n/100
        // 0 -> 0 => n/100
        // 1..99 -> 0 => n/100 + 1
        // 1..99 -> 1..99 => n/100 + 1 wenn am Ende übergang

        let (d, n) = s.split_at(1);
        let (d, n) = (d.chars().nth(0).unwrap(), n.parse::<usize>().unwrap());
        let prev = self.pos;

        self.pos = match (d, n) {
            ('R', n) => (self.pos + n as i32) % 100,
            ('L', n) => ((self.pos - n as i32) % 100 + 100) % 100,
            _ => panic!("{},{}", d, n),
        };

        self.passed_zeros += n / 100;
        if prev != 0 {
            self.passed_zeros += match d {
                'R' if prev > self.pos => 1,
                'L' if prev < self.pos => 1,
                _ if self.pos == 0 => 1,
                _ => 0,
            };
        }

        self.turns.push((d, n));
        if self.pos == 0 {
            self.zeros += 1;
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
    let data: Vec<&str> = data.split('\n').filter(|l| !l.is_empty()).collect();

    let mut dial = Dial::new(50);
    data.iter().for_each(|s| dial.turn(s));
    println!("Part1: Password {}", dial.zeros);
    println!("Part2: Password {}", dial.passed_zeros);
}
