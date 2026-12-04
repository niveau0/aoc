use std::collections::{HashMap, HashSet};
use std::fmt::Display;
#[cfg(target_family = "unix")]
use termion;

#[derive(Debug, Clone)]
pub struct Map<A: Eq + Display + Clone + Copy> {
    content: Vec<Vec<A>>,
    width: usize,
    height: usize,
    wall_token: Option<A>,
    goal_token: Option<A>,
    marker_token: Option<A>,
}

impl<A: Eq + Display + Clone + Copy> From<Vec<Vec<A>>> for Map<A> {
    fn from(value: Vec<Vec<A>>) -> Self {
        Map::new(value)
    }
}

impl<A: Eq + Display + Clone + Copy> Map<A> {
    pub fn new(content: Vec<Vec<A>>) -> Self {
        let height = content.len();
        if height < 1 {
            panic!("Empty map")
        }
        let width = content[0].len();
        if !content.iter().all(|row| row.len() == width) {
            panic!("Map not rectangular");
        }
        Map {
            content,
            width,
            height,
            wall_token: None,
            goal_token: None,
            marker_token: None,
        }
    }

    pub fn with_wall(mut self, wall_token: A) -> Self {
        self.wall_token = Some(wall_token);
        self
    }

    pub fn with_goal(mut self, goal_token: A) -> Self {
        self.goal_token = Some(goal_token);
        self
    }

    pub fn with_marker(mut self, marker_token: A) -> Self {
        self.marker_token = Some(marker_token);
        self
    }

    pub fn is_inside(&self, pos: (usize, usize)) -> bool {
        pos.0 < self.width && pos.1 < self.height
    }

    pub fn token(&self, pos: (usize, usize)) -> Option<A> {
        if self.is_inside(pos) {
            Some(self.content[pos.1][pos.0])
        } else {
            None
        }
    }

    fn cost(&self, pos: (usize, usize), goal: (usize, usize)) -> usize {
        // for dijkstra this should be 0
        pos.0.abs_diff(goal.0) + pos.1.abs_diff(goal.1)
    }

    pub fn find_best_path(
        &self,
        start: (usize, usize),
        end: (usize, usize),
    ) -> Option<Vec<(usize, usize)>> {
        let mut open_set = HashSet::new();
        open_set.insert(start);

        let mut came_from = HashMap::<(usize, usize), (usize, usize)>::new();
        let mut cheapest_to_node = HashMap::<(usize, usize), usize>::new();
        cheapest_to_node.insert(start, 0);

        let mut best_cost_via_node = HashMap::<(usize, usize), usize>::new();
        best_cost_via_node.insert(start, self.cost(start, end));

        loop {
            if open_set.is_empty() {
                break;
            }
            let (current, _) = {
                open_set
                    .iter()
                    .filter_map(|pos| best_cost_via_node.get(pos).map(|cost| (*pos, cost)))
                    .min_by(|a, b| a.1.cmp(b.1))
                    .unwrap()
            };

            if current == end {
                return Some(self.reconstruct_path(&came_from, end));
                // } else {
                //     let path = self.reconstruct_path(&came_from, current);
                //     self.print_map((&'O', &path.iter().cloned().collect()));
                //     std::io::stdin().read(&mut [0u8]).unwrap();
            }

            open_set.remove(&current);

            for neighbor in self.neighbors(&current) {
                let tentative_cost = cheapest_to_node[&current] + 1; // d(current, neighbor);
                let neighbor_cost = cheapest_to_node.get(&neighbor).unwrap_or(&usize::MAX);
                if tentative_cost < *neighbor_cost {
                    came_from.insert(neighbor, current);
                    cheapest_to_node.insert(neighbor, tentative_cost);
                    best_cost_via_node.insert(neighbor, tentative_cost + self.cost(neighbor, end));
                    if !open_set.contains(&neighbor) {
                        open_set.insert(neighbor);
                    }
                }
            }
        }
        None
    }

    fn neighbors(&self, pos: &(usize, usize)) -> Vec<(usize, usize)> {
        let mut neighbors = Vec::new();

        if !self.is_wall((pos.0 + 1, pos.1)) {
            neighbors.push((pos.0 + 1, pos.1));
        }
        if pos.0 > 0 && !self.is_wall((pos.0 - 1, pos.1)) {
            neighbors.push((pos.0 - 1, pos.1));
        }
        if !self.is_wall((pos.0, pos.1 + 1)) {
            neighbors.push((pos.0, pos.1 + 1));
        }
        if pos.1 > 0 && !self.is_wall((pos.0, pos.1 - 1)) {
            neighbors.push((pos.0, pos.1 - 1));
        }
        neighbors
    }
    fn reconstruct_path(
        &self,
        came_from: &HashMap<(usize, usize), (usize, usize)>,
        mut current: (usize, usize),
    ) -> Vec<(usize, usize)> {
        let mut total_path = vec![current];
        while let Some(&parent) = came_from.get(&current) {
            total_path.push(parent);
            current = parent;
        }
        total_path.reverse();
        total_path
    }

    /// Checks if the specified position is the goal. If no goal token is set, this function always returns false.
    pub fn is_goal(&self, pos: (usize, usize)) -> bool {
        if !self.is_inside(pos) {
            return false;
        }
        self.goal_token
            .map(|g| self.content[pos.1][pos.0] == g)
            .unwrap_or(false)
    }

    /// Inserts a wall at the specified position. If no wall token is set, this function does nothing.
    pub fn insert_wall(&mut self, pos: &(usize, usize)) {
        if let Some(w) = self.wall_token {
            self.content[pos.1][pos.0] = w;
        }
    }

    /// Checks if the specified position is a wall. If no wall token is set, this function always returns false.
    /// If the position is out of bounds, this function also returns true.
    pub fn is_wall(&self, pos: (usize, usize)) -> bool {
        if !self.is_inside(pos) {
            return true;
        }
        self.wall_token
            .map(|w| self.content[pos.1][pos.0] == w)
            .unwrap_or(false)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn find_token(&self, token: A) -> (usize, usize) {
        for r in 0..self.height {
            for c in 0..self.width {
                if self.content[r][c] == token {
                    return (c, r);
                }
            }
        }
        panic!("No {} found", token)
    }

    #[cfg(target_family = "windows")]
    fn clear(&self) {}
    #[cfg(target_family = "unix")]
    fn clear(&self) {
        print!("{}", termion::clear::All);
    }
    #[cfg(target_family = "windows")]
    fn goto(&self, _pos: (usize, usize)) {}
    #[cfg(target_family = "unix")]
    fn goto(&self, pos: (usize, usize)) {
        print!("{}", termion::cursor::Goto(pos.0 as u16, pos.1 as u16));
    }

    /// Prints the map with a marker at the specified positions. The marker is a tuple of a displayable object and a set of positions.
    pub fn print_map(&self, marker_positions: Option<&HashSet<(usize, usize)>>) {
        self.clear();
        (0..self.height).for_each(|y| {
            (0..self.width).for_each(|x| {
                self.goto((x + 1, y + 1));
                if let Some(marker) = self.marker_token
                    && let Some(positions) = marker_positions
                    && positions.contains(&(x, y))
                {
                    print!("{}", marker);
                } else {
                    print!("{}", self.content[y][x]);
                }
            });
            println!();
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Compass {
    N = 1,
    E = 2,
    S = 4,
    W = 8,
}

impl Compass {
    pub fn inverted(&self) -> Compass {
        match self {
            Compass::N => Compass::S,
            Compass::E => Compass::W,
            Compass::S => Compass::N,
            Compass::W => Compass::E,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum FullCompass {
    N = 1,
    NE = 2,
    E = 4,
    SE = 8,
    S = 16,
    SW = 32,
    W = 64,
    NW = 128,
}

impl FullCompass {
    pub fn inverted(&self) -> FullCompass {
        match self {
            FullCompass::N => FullCompass::S,
            FullCompass::NE => FullCompass::SW,
            FullCompass::E => FullCompass::W,
            FullCompass::SE => FullCompass::NW,
            FullCompass::S => FullCompass::N,
            FullCompass::SW => FullCompass::NE,
            FullCompass::W => FullCompass::E,
            FullCompass::NW => FullCompass::SE,
        }
    }
}
