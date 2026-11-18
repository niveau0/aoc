use std::{env, fs, ops::Range, path::Path, time::Instant};

fn main() {
    let start = Instant::now();
    let (ranges, ingredients) = parse();
    let dur = start.elapsed();
    println!("Parse total: {:?}", dur);
    let start = Instant::now();
    task(ranges, ingredients);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);
}

fn parse() -> (Vec<Range<u64>>, Vec<u64>) {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let (ranges, ingredients) = data.split_once("\n\n").unwrap();

    let ranges: Vec<Range<u64>> = ranges
        .trim()
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.split_once("-").unwrap())
        .map(|(s, e)| (s.parse::<u64>().unwrap(), e.parse::<u64>().unwrap()))
        .map(|(s, e)| Range {
            start: s,
            end: e + 1,
        })
        .collect();
    let ingredients: Vec<u64> = ingredients
        .trim()
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.parse::<u64>().unwrap())
        .collect();

    (ranges, ingredients)
}

fn task(ranges: Vec<Range<u64>>, ingredients: Vec<u64>) {
    println!("Part1: Sum {}", find_in_range(&ranges, &ingredients));
    println!("Part2: Sum {}", find_all(ranges));
}

fn find_in_range(ranges: &[Range<u64>], ingredients: &[u64]) -> usize {
    ingredients
        .iter()
        .filter_map(|ing| ranges.iter().find(|r| r.contains(ing)))
        .count()
}

fn find_all(mut ranges: Vec<Range<u64>>) -> u64 {
    ranges.sort_by(|a, b| a.start.cmp(&b.start));

    let mut count = 0;
    let mut end = 0;
    for r in ranges {
        if r.end < end {
            continue;
        }
        count += r.end - if r.start < end { end } else { r.start };
        end = r.end;
    }
    count
}
