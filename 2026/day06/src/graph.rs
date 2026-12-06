use std::collections::HashMap;

pub type Node = i32;
pub type Graph = HashMap<Node, Vec<Node>>;

pub const CORNER_DEGREE: usize = 2;

pub fn parse(input: &str) -> Graph {
    build_graph(&parse_connections(input))
}

fn parse_connections(input: &str) -> Vec<(Node, Vec<Node>)> {
    input
        .lines()
        .map(|line| {
            let (node, neighbors) = line.split_once('-').unwrap();
            (
                node.parse().unwrap(),
                neighbors.split(',').map(|n| n.parse().unwrap()).collect(),
            )
        })
        .collect()
}

fn build_graph(connections: &[(Node, Vec<Node>)]) -> Graph {
    connections
        .iter()
        .flat_map(|(node, neighbors)| {
            neighbors
                .iter()
                .flat_map(move |&neighbor| [(*node, neighbor), (neighbor, *node)])
        })
        .fold(Graph::new(), |mut graph, (from, to)| {
            graph.entry(from).or_default().push(to);
            graph
        })
}

pub fn corners(graph: &Graph) -> impl Iterator<Item = Node> + '_ {
    graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == CORNER_DEGREE)
        .map(|(&node, _)| node)
}
