use std::{env, fs, path::Path};

#[derive(Debug, Clone)]
struct Handheld {
    a: usize,
    b: usize,
    c: usize,
    program: Vec<u32>,
    instruction_pointer: usize,
    output: Vec<u32>,
}

impl Handheld {
    fn new(a: usize, b: usize, c: usize, program: Vec<u32>) -> Self {
        Handheld {
            a,
            b,
            c,
            program,
            instruction_pointer: 0,
            output: vec![],
        }
    }

    fn next(&mut self) -> Option<(OpCode, Operand)> {
        if self.instruction_pointer >= self.program.len() - 1 {
            return None;
        }
        let opcode = self.program[self.instruction_pointer];
        let operand = self.program[self.instruction_pointer + 1];
        self.instruction_pointer += 2;
        Some((opcode.into(), Operand(operand as usize)))
    }

    fn combo_value(&self, operand: Operand) -> Operand {
        match operand.0 {
            0..=3 => Operand(operand.0 as usize),
            4 => Operand(self.a),
            5 => Operand(self.b),
            6 => Operand(self.c),
            _ => panic!("Illegal operand"),
        }
    }

    fn run(&mut self) -> bool {
        let Some((opcode, operand)) = self.next() else {
            return false;
        };

        match opcode {
            OpCode::Adv => self.a /= 2usize.pow(self.combo_value(operand).0 as u32),
            OpCode::Bxl => self.b ^= operand.0,
            OpCode::Bst => self.b = self.combo_value(operand).0 % 8,
            OpCode::Jnz => {
                if self.a != 0 {
                    self.instruction_pointer = operand.0 as usize
                }
            }
            OpCode::Bxc => self.b ^= self.c,
            OpCode::Out => self.output.push(self.combo_value(operand).0 as u32 % 8),
            OpCode::Bdv => self.b = self.a / 2usize.pow(self.combo_value(operand).0 as u32),
            OpCode::Cdv => self.c = self.a / 2usize.pow(self.combo_value(operand).0 as u32),
        };
        true
    }

    fn print(&self) {
        println!(
            "{}",
            self.output
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<String>>()
                .join(",")
        );
    }
}
enum OpCode {
    Adv,
    Bxl,
    Bst,
    Jnz,
    Bxc,
    Out,
    Bdv,
    Cdv,
}

impl From<u32> for OpCode {
    fn from(value: u32) -> Self {
        match value {
            0 => Self::Adv,
            1 => Self::Bxl,
            2 => Self::Bst,
            3 => Self::Jnz,
            4 => Self::Bxc,
            5 => Self::Out,
            6 => Self::Bdv,
            7 => Self::Cdv,
            _ => panic!("Unknown instruction"),
        }
    }
}

struct Operand(usize);

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let (r, p) = data.split_once("\n\n").unwrap();
    let register = r
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(|l| l["Register A: ".len()..].parse::<usize>().unwrap())
        .collect::<Vec<usize>>();
    let handheld = Handheld::new(
        register[0],
        register[1],
        register[2],
        p.strip_prefix("Program: ")
            .unwrap()
            .strip_suffix("\n")
            .unwrap()
            .split(',')
            .map(|c| c.parse::<u32>().unwrap())
            .collect::<Vec<u32>>(),
    );

    part1(handheld.clone());
    part2(handheld);
}

fn part1(mut handheld: Handheld) {
    loop {
        if !handheld.run() {
            break;
        }
    }

    handheld.print();
}

fn part2(mut handheld: Handheld) {
    let reset = handheld.clone();
    let expected = &reset.program;

    // this was found by try and error :(
    let mut a = 202366627359274;
    println!("{:b} {}", a, a);

    loop {
        if handheld.run() {
            if handheld.output.len() <= expected.len()
                && expected[..handheld.output.len()] == handheld.output
            {
                if handheld.output.len() > 7 {
                    println!("{:?}", handheld.output);
                }
                continue;
            }
            handheld = reset.clone();
            // a += 268435456;
            a += 1;
            handheld.a = a;
        } else if *expected == handheld.output {
            println!("a {}", a);
            break;
        } else {
            handheld = reset.clone();
            // a += 268435456;
            a += 1;
            handheld.a = a;
        }
    }
    println!("Seed: {}", a);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let mut h = Handheld::new(10, 0, 9, vec![2, 6]);
        while h.run() {}
        assert!(h.b == 1)
    }

    #[test]
    fn test_2() {
        let mut h = Handheld::new(10, 1, 9, vec![5, 0, 5, 1, 5, 4]);
        while h.run() {}
        assert!(h.output == vec![0, 1, 2])
    }

    #[test]
    fn test_3() {
        let mut h = Handheld::new(2024, 1, 9, vec![0, 1, 5, 4, 3, 0]);
        while h.run() {}
        assert!(h.output == vec![4, 2, 5, 6, 7, 7, 7, 7, 3, 1, 0])
    }

    #[test]
    fn test_4() {
        let mut h = Handheld::new(2024, 29, 9, vec![1, 7]);
        while h.run() {}
        assert!(h.b == 26)
    }

    #[test]
    fn test_5() {
        let mut h = Handheld::new(0, 2024, 43690, vec![4, 0]);
        while h.run() {}
        assert!(h.b == 44354)
    }
}
