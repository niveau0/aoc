use std::{collections::HashMap, env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: HashMap<u64, Vec<u64>> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.split_once(':').unwrap())
        .map(|(l, r)| {
            (
                l.parse::<u64>().unwrap(),
                r.split(' ')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse::<u64>().unwrap())
                    .collect::<Vec<u64>>(),
            )
        })
        .collect();

    part1(&data.clone());

    part2(&data.clone());
}

fn part1(data: &HashMap<u64, Vec<u64>>) {
    let sum: u64 = data
        .iter()
        .filter(|(k, v)| calc(k, v))
        .map(|(k, _)| k)
        .sum();
    println!("{}", sum)
}

fn calc(&value: &u64, params: &Vec<u64>) -> bool {
    let lowest: u64 = params.iter().sum();
    let highest: u64 = params.iter().product();

    if value == lowest || value == highest {
        return true;
    }
    let bits: u32 = (params.len() - 1) as u32;
    let bitval = 2u64.pow(bits);
    (0..bitval)
        .find(|n| {
            let mut test = params[0];
            (1..params.len()).enumerate().for_each(|(idx, p)| {
                test = if n & 2u64.pow(idx as u32) == 0 {
                    test * params[p]
                } else {
                    test + params[p]
                }
            });
            test == value
        })
        .is_some()
}

fn part2(data: &HashMap<u64, Vec<u64>>) {
    let sum: u64 = data
        .iter()
        .filter(|(k, v)| calc(k, v))
        .map(|(k, _)| k)
        .sum();
    let sum2 = data
        .iter()
        .filter(|(k, v)| !calc(k, v))
        .filter(|(k, v)| calc_recursive(k, v[0], &v[1..], &['+', '*', '|']))
        .map(|(k, _)| k)
        .sum::<u64>();
    println!("{} {} total {}", sum, sum2, sum + sum2);
}

fn calc_recursive(&value: &u64, result: u64, params: &[u64], ops: &[char]) -> bool {
    if params.len() == 0 {
        return value == result;
    }

    ops.iter().any(|op| {
        let result = match op {
            '*' => result * params[0],
            '|' => format!("{}{}", result, params[0]).parse::<u64>().unwrap(),
            _ => result + params[0],
        };
        calc_recursive(&value, result, &params[1..], ops)
    })
}
