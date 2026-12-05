use std::{collections::HashSet, env, fs, path::Path};

use itertools::Itertools;

#[derive(PartialEq, Debug)]
enum Operator {
    Add,
    Mul,
    Div,
    ReplaceDigits(u64),
    ReplaceOctal,
    Backspace,
}

struct FanceMicrowave {
    display: u64,
}

impl FanceMicrowave {
    pub fn new() -> Self {
        FanceMicrowave { display: 0 }
    }

    pub fn display(&self) -> u64 {
        self.display
    }

    pub fn press(&mut self, button: &str) -> u64 {
        let prev = self.display;
        let (value, operator) = Self::analyse_button(button);
        match operator {
            Operator::Add => self.display = self.display * 10 + value,
            Operator::Mul => self.display *= value,
            Operator::Div => self.display /= value,
            Operator::ReplaceDigits(to_digit) => self.replace_digits(value, to_digit),
            Operator::ReplaceOctal => self.replace_octal(),
            Operator::Backspace => self.display /= 10,
        }

        if self.display > 9999 {
            self.display = prev;
        }
        self.display
    }

    fn replace_octal(&mut self) {
        self.display = format!("{:o}", self.display).parse().unwrap();
    }

    fn analyse_button(button: &str) -> (u64, Operator) {
        if !button.starts_with('[') || !button.ends_with(']') {
            panic!("Invalid button {}", button);
        }
        let inner = &button[1..button.len() - 1];

        match inner {
            s if inner.len() == 1 => (s.parse().unwrap(), Operator::Add),
            s if s.starts_with('*') => (s[1..].parse().unwrap(), Operator::Mul),
            s if s.starts_with('/') => (s[1..].parse().unwrap(), Operator::Div),
            s if s.contains("->") => {
                let (from_digit, to_digit) = s.split_once("->").unwrap();
                (
                    from_digit.parse().unwrap(),
                    Operator::ReplaceDigits(to_digit.parse().unwrap()),
                )
            }
            "oct" => (0, Operator::ReplaceOctal),
            "bksp" => (0, Operator::Backspace),
            _ => panic!("Invalid button {}", button),
        }
    }

    fn replace_digits(&mut self, from_digit: u64, to_digit: u64) {
        let mut source = self.display;
        let mut pos = 1;
        let mut result = 0;

        loop {
            let digit = source % 10;

            if digit == from_digit {
                result += to_digit * pos;
            } else {
                result += digit * pos;
            }

            source /= 10;

            if source == 0 {
                break;
            }

            pos *= 10;
        }

        self.display = result;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<&str> = data.split_whitespace().filter(|l| !l.is_empty()).collect();
    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

fn part1(data: &Vec<&str>) {
    let mut numbers = HashSet::new();

    for len in 0..=3 {
        let perms = (0..len).map(|_| data.iter()).multi_cartesian_product();
        perms.for_each(|buttons| {
            let mut micro = FanceMicrowave::new();
            for b in buttons {
                micro.press(b);
                numbers.insert(micro.display());
            }
        });
    }
    println!("Sum {}", numbers.iter().sum::<u64>());
}

fn part2(data: &Vec<&str>) {
    let mut numbers = HashSet::new();
    let mut pending = vec![0u64];

    // using all permutations is not working if you can press buttons forever
    // =>
    // 1. store any non-reached value by pressing a button in a in a list. Start with initial 0 value.
    // 2. again run all buttons on these values
    //
    // this detemines because due to the cap of part2, only 0-9999 may be found.
    while let Some(display) = pending.pop() {
        for button in data {
            let mut micro = FanceMicrowave { display };

            micro.press(button);
            let next = micro.display();

            if numbers.insert(next) {
                pending.push(next);
            }
        }
    }
    println!("Sum {}", numbers.iter().sum::<u64>());
}

#[cfg(test)]
mod tests {
    use crate::FanceMicrowave;

    use super::*;

    #[test]
    fn test_replace_octal() {
        let mut micro = FanceMicrowave::new();
        micro.press("[1]");
        micro.press("[2]");
        micro.press("[3]");
        assert_eq!(123, micro.display());
        micro.replace_octal();
        assert_eq!(173, micro.display());
        micro.replace_octal();
        assert_eq!(255, micro.display());
    }

    #[test]
    fn test_replace_digit() {
        let mut micro = FanceMicrowave::new();
        micro.press("[1]");
        micro.press("[0]");
        micro.press("[1]");
        assert_eq!(101, micro.display());
        micro.press("[1->8]");
        assert_eq!(808, micro.display());

        let mut micro = FanceMicrowave::new();
        assert_eq!(0, micro.display());
        micro.press("[0->4]");
        assert_eq!(4, micro.display());
    }

    #[test]
    fn test_analyse_button() {
        assert_eq!(FanceMicrowave::analyse_button("[2]"), (2, Operator::Add));
        assert_eq!(
            FanceMicrowave::analyse_button("[1->8]"),
            (1, Operator::ReplaceDigits(8))
        );
        assert_eq!(
            FanceMicrowave::analyse_button("[oct]"),
            (0, Operator::ReplaceOctal)
        );
    }

    #[test]
    fn test_mul_operator() {
        let mut micro = FanceMicrowave::new();
        micro.press("[1]");
        micro.press("[2]");
        micro.press("[3]");
        micro.press("[*2]");
        assert_eq!(246, micro.display());
    }

    #[test]
    fn test_div_operator() {
        let mut micro = FanceMicrowave::new();
        micro.press("[1]");
        micro.press("[4]");
        micro.press("[4]");
        micro.press("[/12]");
        assert_eq!(12, micro.display());
    }

    #[test]
    fn test_bksp_operator() {
        let mut micro = FanceMicrowave::new();
        micro.press("[1]");
        micro.press("[2]");
        micro.press("[bksp]");
        assert_eq!(1, micro.display());
        micro.press("[bksp]");
        assert_eq!(0, micro.display());
        micro.press("[bksp]");
        assert_eq!(0, micro.display());
    }

    #[test]
    fn test_fance_microwave_examples() {
        let mut micro = FanceMicrowave::new();
        assert_eq!(9, micro.press("[9]"));
        assert_eq!(99, micro.press("[9]"));
        assert_eq!(143, micro.press("[oct]"));
    }
}
