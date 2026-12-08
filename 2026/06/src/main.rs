use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    hash::Hash,
    path::Path,
};

use util::graph::{Graph, NodeType};

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Hash, Clone)]
struct LightId(u64);

#[derive(Debug, Eq, PartialEq)]
struct Light {
    id: LightId,
}

impl NodeType for Light {
    type Id = LightId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl Light {
    pub fn new(id: LightId) -> Self {
        Self { id }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = args.get(1).expect("Missing file parameter");
    if !Path::new(file).exists() {
        panic!("No such file {}", file);
    }
    let data = fs::read_to_string(file).expect("Something went wrong reading the file");
    let mut lights = Graph::default();
    data.lines().filter(|l| !l.is_empty()).for_each(|line| {
        let (id, connected) = line.split_once('-').unwrap();
        let light_id = LightId(id.parse().unwrap());
        lights.add_node(Light::new(light_id));

        for connected_light in connected.split(',') {
            let connected_light_id = LightId(connected_light.parse().unwrap());
            let connected_light = Light::new(connected_light_id);
            lights.add_node(connected_light);
            lights.add_edge(light_id, connected_light_id);
        }
    });

    println!("{}", &lights);

    println!("## Part 1");
    part1(&lights);

    println!("## Part 2");
    //part2();
}

fn part1(lights: &Graph<Light>) {
    let center = lights
        .nodes()
        .iter()
        .map(|&light| {
            let distances = bfs(light.id(), &lights);
            let max_distance = distances.values().max().unwrap();

            (light, *max_distance)
        })
        .min_by_key(|(_, distance)| *distance);

    dbg!(center);
}

fn bfs(start: LightId, lights: &Graph<Light>) -> HashMap<LightId, u64> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let next_distance = distances[&current] + 1;

        if let Some(light) = lights.find(&current) {
            for &connected in &lights.connected_to(light.id()) {
                let id = connected.id();
                if distances.contains_key(&id) {
                    continue;
                }

                distances.insert(id, next_distance);
                queue.push_back(id);
            }
        }
    }

    distances
}
