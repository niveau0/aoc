use std::{
    collections::{HashMap, HashSet},
    env, fs,
    hash::Hash,
    ops::Deref,
    path::Path,
    sync::atomic::AtomicU64,
    time::Instant,
};

use itertools::Itertools;

fn main() {
    let start = Instant::now();
    let junctions = parse();
    let dur = start.elapsed();
    println!("Parse total: {:?}", dur);

    let start = Instant::now();
    task(junctions.clone(), false);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);

    let start = Instant::now();
    task(junctions, true);
    let dur = start.elapsed();
    println!("Task total: {:?}", dur);
}

fn distance(j1: &Junction, j2: &Junction) -> f64 {
    let dx = j1.x - j2.x;
    let dy = j1.y - j2.y;
    let dz = j1.z - j2.z;
    ((dx * dx + dy * dy + dz * dz) as f64).sqrt()
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct Junction {
    x: i64,
    y: i64,
    z: i64,
}

static ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Circuit(HashSet<Junction>, u64);

impl Circuit {
    fn new(j: Junction) -> Self {
        Circuit(
            HashSet::from_iter([j]),
            ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        )
    }
    fn id(&self) -> u64 {
        self.1
    }
}

impl Deref for Circuit {
    type Target = HashSet<Junction>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn parse() -> Vec<Junction> {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }

    let data = fs::read_to_string(file).expect("Something went wrong reading the file");

    let data = data.trim().split('\n').filter(|l| !l.is_empty());
    data.map(|l| {
        l.split(",")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<i64>().unwrap())
            .collect::<Vec<i64>>()
    })
    .map(|v| Junction {
        x: v[0],
        y: v[1],
        z: v[2],
    })
    .collect()
}

fn task(junctions: Vec<Junction>, part2: bool) {
    let mut lenvec = Vec::new();

    for i in 0..junctions.len() - 1 {
        for j in i + 1..junctions.len() {
            let len = distance(&junctions[i], &junctions[j]);
            lenvec.push((len, junctions[i].clone(), junctions[j].clone()));
        }
    }
    lenvec.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut circuits = HashMap::new();
    let mut junc_to_circuit = HashMap::new();
    junctions.into_iter().for_each(|j| {
        let circuit = Circuit::new(j.clone());
        junc_to_circuit.insert(j, circuit.id());
        circuits.insert(circuit.id(), circuit);
    });

    let max = if part2 {
        lenvec.len()
    } else if lenvec.len() < 1000 {
        10
    } else {
        1000
    };
    (0..max).for_each(|i| {
        if circuits.len() == 1 {
            return;
        }
        let (_, j1, j2) = &lenvec[i];
        let circuit_id1 = *junc_to_circuit.get(j1).unwrap();
        let circuit_id2 = *junc_to_circuit.get(j2).unwrap();
        if circuit_id1 != circuit_id2 {
            let c2 = circuits.get(&circuit_id2).cloned().unwrap();
            let c1 = circuits.get_mut(&circuit_id1).unwrap();
            c1.0.extend(c2.0.clone());
            for j in c2.0 {
                junc_to_circuit.insert(j, circuit_id1);
            }
            circuits.remove(&circuit_id2);
        }
        if circuits.len() == 1 {
            println!("x*x {}", j1.x * j2.x);
        }
    });
    let top_3 = circuits
        .values()
        .sorted_by_key(|c| c.len())
        .rev()
        .take(3)
        .collect::<Vec<&Circuit>>();
    let size = top_3.iter().map(|c| c.len()).product::<usize>();
    println!("Product: {size}");
}
