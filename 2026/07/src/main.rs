use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::Path,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let data: Vec<&str> = data
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.trim_end())
        .collect();
    println!("## Part 1");
    part1(&data);

    println!("## Part 2");
    part2(&data);
}

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
struct Id(String);

#[derive(Debug, Clone)]
struct Range(Id, Id);

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
struct OpId(usize);

#[derive(Debug, Clone)]
enum Operation {
    At {
        id: Id,
        x: i64,
        y: i64,
    },
    Relative {
        id: Id,
        x: i64,
        y: i64,
        reference: Id,
    },
    Between {
        id: Id,
        range: Range,
    },
}

impl Operation {
    fn involved_ids(&self) -> Vec<&Id> {
        match self {
            Self::At { id, .. } => vec![id],
            Self::Relative { id, reference, .. } => {
                vec![id, reference]
            }
            Self::Between {
                id,
                range: Range(l, r),
            } => vec![id, l, r],
        }
    }
}

struct Resolver {
    operations: Vec<Operation>,
    index: HashMap<Id, Vec<OpId>>,
}

impl Resolver {
    fn new(operations: Vec<Operation>) -> Self {
        let mut index: HashMap<Id, Vec<OpId>> = HashMap::new();

        for (i, op) in operations.iter().enumerate() {
            let op_id = OpId(i);

            for id in op.involved_ids() {
                index.entry(id.clone()).or_default().push(op_id.clone());
            }
        }

        Self { operations, index }
    }

    fn resolve(&self, id: &Id, visited: &mut HashSet<OpId>) -> Option<Position> {
        let ops = self.index.get(id)?;

        for op_id in ops {
            if !visited.insert(op_id.clone()) {
                continue;
            }
            let Some(op) = self.operations.get(op_id.0) else {
                return None;
            };
            println!("Resolving op: {:?}", op);

            let pos = (|| -> Option<Position> {
                match op {
                    Operation::At { id: _, x, y } => Some(Position(*x, *y)),
                    Operation::Relative {
                        id: op_id,
                        x,
                        y,
                        reference,
                    } => {
                        if id == op_id {
                            let pos = self.resolve(&reference, visited)?;
                            Some(Position(pos.0 + *x, pos.1 + *y))
                        } else {
                            let pos = self.resolve(id, visited)?;
                            Some(Position(pos.0 - *x, pos.1 - *y))
                        }
                    }
                    Operation::Between { id: op_id, range } => {
                        if id == op_id {
                            let pos1 = self.resolve(&range.0, visited)?;
                            let pos2 = self.resolve(&range.1, visited)?;
                            Some(Position((pos1.0 + pos2.0) / 2, (pos1.1 + pos2.1) / 2))
                        } else if id == &range.0 {
                            let pos1 = self.resolve(op_id, visited)?;
                            let pos2 = self.resolve(&range.1, visited)?;
                            Some(Position(2 * pos1.0 - pos2.0, 2 * pos1.1 - pos2.1))
                        } else if id == &range.1 {
                            let pos1 = self.resolve(op_id, visited)?;
                            let pos2 = self.resolve(&range.0, visited)?;
                            Some(Position(2 * pos1.0 - pos2.0, 2 * pos1.1 - pos2.1))
                        } else {
                            None
                        }
                    }
                }
            })();
            visited.remove(op_id);
            if pos.is_some() {
                return pos;
            }
        }
        None
    }
}

struct Position(i64, i64);

fn part1(data: &Vec<&str>) {
    let ops: Vec<Operation> = data.iter().map(|s| resolve_op(s)).collect();
    let resolver = Resolver::new(ops);
    let mut visited = HashSet::new();
    let Some(pos) = resolver.resolve(&Id("SHOVEL".to_string()), &mut visited) else {
        panic!("No shovel found");
    };
    println!("{},{}", pos.0, pos.1);
}

// SCPTNS is between X and HSGQ
fn part2(data: &Vec<&str>) {
    let ops: Vec<Operation> = data.iter().map(|s| resolve_op(s)).collect();
    let resolver = Resolver::new(ops);
    let mut visited = HashSet::new();
    let Some(pos) = resolver.resolve(&Id("X".to_string()), &mut visited) else {
        panic!("No X found");
    };
    println!("{},{}", pos.0, pos.1);
}

fn resolve_op(s: &str) -> Operation {
    match s {
        _ if s.contains("is at") => {
            let (id, (x, y)) = s
                .split_once(" is at ")
                .map(|(l, r)| {
                    (
                        Id(l.to_string()),
                        r.split_once(',')
                            .map(|(l, r)| (l.parse().unwrap(), r.parse().unwrap()))
                            .unwrap(),
                    )
                })
                .unwrap();
            Operation::At { id, x, y }
        }
        _ if s.contains("is between") => {
            let (id, range) = s
                .split_once(" is between ")
                .map(|(l, r)| {
                    (
                        Id(l.to_string()),
                        r.split_once(" and ")
                            .map(|(l, r)| Range(Id(l.to_string()), Id(r.to_string())))
                            .unwrap(),
                    )
                })
                .unwrap();
            Operation::Between { id, range }
        }
        _ if s.contains(" from ") => {
            let (id, ((x, y), reference)) = s
                .split_once(" is ")
                .map(|(l, r)| {
                    (
                        Id(l.to_string()),
                        r.split_once(" from ")
                            .map(|(l, r)| {
                                (
                                    l.split_once(',')
                                        .map(|(l, r)| (l.parse().unwrap(), r.parse().unwrap()))
                                        .unwrap(),
                                    Id(r.to_string()),
                                )
                            })
                            .unwrap(),
                    )
                })
                .unwrap();
            Operation::Relative {
                id,
                x,
                y,
                reference,
            }
        }
        _ => panic!("Wtf {}", s),
    }
}
