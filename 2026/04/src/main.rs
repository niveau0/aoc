use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<&str> = data
        .split('\n')
        .map(|l| l.trim_end())
        .filter(|l| !l.is_empty())
        .collect();

    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

fn part1(data: &Vec<&str>) {
    let sum = data
        .iter()
        .map(|line| {
            let mut instructions_len = 1;
            'retry: loop {
                let mut instructions = vec![None; instructions_len];

                for (idx, c) in line.chars().enumerate() {
                    // each prefix character must repeat at the same positions for the current modulo.
                    // e.g. for a prefix of length 5, each 5th position must be the same character
                    // or a wildcard.
                    let pos = idx % instructions_len;
                    let p = instructions[pos];
                    match p {
                        Some(p) if p == c || c == '?' => continue,
                        Some(_) => {
                            // if the prefix does not match, start again, with a new modulo value (here called: prefix_len)
                            instructions_len += 1;
                            continue 'retry;
                        }
                        None if c == '?' => continue,
                        None => instructions[pos] = Some(c), // character found that will occupy this position
                    }
                }
                break;
            }
            // println!("Final prefix len: {}", prefix_len)
            instructions_len
        })
        .sum::<usize>();
    println!("Sum: {}", sum)
}

fn part2(data: &Vec<&str>) {
    let data = data.join("");
    part1(&vec![data.as_str()]);
}
