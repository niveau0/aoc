use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphType {
    Directed,
    Undirected,
}

pub trait NodeType {
    type Id: Hash + Eq + Ord + Clone + Debug;

    fn id(&self) -> Self::Id;
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct Node<N: NodeType>(N);

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Edge<Id> {
    from: Id,
    to: Id,
}

pub struct Graph<N: NodeType> {
    graph_type: GraphType,
    nodes: HashMap<N::Id, Node<N>>,
    edges: Vec<Edge<N::Id>>,
}

impl<N: NodeType> Display for Graph<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Graph {{")?;
        writeln!(f)?;
        for node in self.nodes.values() {
            write!(f, "  Node: {:?}", node.0.id())?;
            writeln!(f)?;
        }
        for edge in &self.edges {
            write!(f, "  Edge: ({:?}, {:?})", edge.from, edge.to)?;
            writeln!(f)?;
        }
        write!(f, "}}")
    }
}

impl<N: NodeType> Graph<N> {
    pub fn new(graph_type: GraphType) -> Self {
        Graph {
            graph_type,
            nodes: HashMap::new(),
            edges: vec![],
        }
    }

    pub fn add_node(&mut self, node: N) -> N::Id {
        let id = node.id();
        self.nodes.insert(id.clone(), Node(node));
        id
    }

    pub fn add_edge(&mut self, left: N::Id, right: N::Id) -> bool {
        if left == right {
            return false;
        }
        let edge = match self.graph_type {
            GraphType::Directed => {
                let edge = Edge {
                    from: left,
                    to: right,
                };
                if self.edges.contains(&edge) {
                    return false;
                }
                edge
            }
            GraphType::Undirected => {
                let edge = if left > right {
                    Edge {
                        from: right.clone(),
                        to: left.clone(),
                    }
                } else {
                    Edge {
                        from: left.clone(),
                        to: right.clone(),
                    }
                };

                if self.edges.contains(&edge) {
                    return false;
                }
                edge
            }
        };

        self.edges.push(edge);
        true
    }

    pub fn find(&self, id: &N::Id) -> Option<&N> {
        self.nodes.get(id).map(|n| &n.0)
    }

    pub fn nodes(&self) -> Vec<&N> {
        self.nodes.values().map(|n| &n.0).collect()
    }

    pub fn edges(&self) -> Vec<Edge<N::Id>> {
        self.edges.clone()
    }

    pub fn connected_to(&self, id: N::Id) -> Vec<&N> {
        let mut result = Vec::new();
        for edge in &self.edges {
            if edge.from == id
                && let Some(node) = self.find(&edge.to)
            {
                result.push(node);
            } else if edge.to == id
                && let Some(node) = self.find(&edge.from)
            {
                result.push(node);
            }
        }
        result
    }

    pub fn graph_type(&self) -> GraphType {
        self.graph_type
    }
}

impl<N: NodeType> Default for Graph<N> {
    fn default() -> Self {
        Self::new(GraphType::Undirected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Hash, Eq, PartialEq, Clone)]
    struct FakeNode(u64);
    impl NodeType for FakeNode {
        type Id = u64;
        fn id(&self) -> Self::Id {
            self.0
        }
    }

    #[test]
    fn test_graph_creation() {
        let graph = Graph::<FakeNode>::default();
        assert!(graph.nodes.is_empty());
        assert!(graph.edges.is_empty());
    }

    #[test]
    fn test_add_node() {
        let mut graph = Graph::<FakeNode>::default();
        let fake = FakeNode(1);
        let id = graph.add_node(fake);
        assert!(graph.find(&id).is_some())
    }

    #[test]
    fn test_add_edge() {
        let mut graph = Graph::<FakeNode>::default();
        let fake1 = FakeNode(1);
        let fake2 = FakeNode(2);
        let id1 = graph.add_node(fake1);
        let id2 = graph.add_node(fake2);
        assert!(graph.add_edge(id1, id2));
        assert!(!graph.add_edge(id1, id2));
        assert!(!graph.add_edge(id2, id1));
    }
}
