pub type Node = usize;

const MAX_DEGREE: usize = 4;
const CORNER_DEGREE: usize = 2;

fn parse_line(line: &str) -> impl Iterator<Item = (Node, Node)> + '_ {
    let mut ids = line.split(['-', ',']).map(|id| id.parse::<Node>().unwrap());
    let from = ids.next().unwrap();
    ids.map(move |to| (from, to))
}

pub struct Graph {
    neighbors: Vec<[Node; MAX_DEGREE]>,
    degrees: Vec<usize>,
}

impl Graph {
    pub fn parse(input: &str) -> Graph {
        let edges: Vec<(Node, Node)> = input.lines().flat_map(parse_line).collect();
        let capacity = edges.iter().map(|&(a, b)| a.max(b)).max().unwrap() + 1;

        edges
            .iter()
            .fold(Graph::with_capacity(capacity), |mut graph, &(a, b)| {
                graph.connect(a, b);
                graph.connect(b, a);
                graph
            })
    }

    fn with_capacity(capacity: usize) -> Graph {
        Graph {
            neighbors: vec![[0; MAX_DEGREE]; capacity],
            degrees: vec![0; capacity],
        }
    }

    fn connect(&mut self, from: Node, to: Node) {
        self.neighbors[from][self.degrees[from]] = to;
        self.degrees[from] += 1;
    }

    pub fn capacity(&self) -> usize {
        self.degrees.len()
    }

    pub fn node_count(&self) -> usize {
        self.degrees.iter().filter(|&&degree| degree > 0).count()
    }

    pub fn neighbors(&self, node: Node) -> &[Node] {
        &self.neighbors[node][..self.degrees[node]]
    }

    pub fn degree(&self, node: Node) -> usize {
        self.degrees[node]
    }

    pub fn any_corner(&self) -> Node {
        self.degrees
            .iter()
            .position(|&degree| degree == CORNER_DEGREE)
            .expect("graph has no corners")
    }
}
