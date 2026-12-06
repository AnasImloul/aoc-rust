use std::iter::successors;

use crate::graph::{Graph, Node};

const MAX_BORDER_DEGREE: usize = 3;

pub type Point = (i32, i32);

pub fn shifted_by((x, y): Point, (dx, dy): Point) -> Point {
    (x + dx, y + dy)
}

pub fn offset_from((x, y): Point, (other_x, other_y): Point) -> Point {
    (x - other_x, y - other_y)
}

pub struct Grid {
    side: usize,
    cells: Vec<Node>,
}

impl Grid {
    pub fn from_graph(graph: &Graph) -> Grid {
        let side = graph.node_count().isqrt();
        let mut cells = first_row(graph, side);

        let mut placed = vec![false; graph.capacity()];
        cells.iter().for_each(|&node| placed[node] = true);

        let cells_with_a_row_below = side * (side - 1);
        for above in 0..cells_with_a_row_below {
            let below = neighbor_below(graph, &placed, cells[above]);
            placed[below] = true;
            cells.push(below);
        }

        Grid { side, cells }
    }

    pub fn center(&self) -> Node {
        let middle = self.side / 2;
        self.cells[middle * self.side + middle]
    }

    pub fn position_of(&self, node: Node) -> Point {
        let index = self
            .cells
            .iter()
            .position(|&cell| cell == node)
            .expect("node is not in the grid");
        ((index % self.side) as i32, (index / self.side) as i32)
    }
}

fn first_row(graph: &Graph, side: usize) -> Vec<Node> {
    let start = (None, graph.any_corner());

    successors(Some(start), |&(previous, node)| {
        graph
            .neighbors(node)
            .iter()
            .copied()
            .find(|&next| Some(next) != previous && graph.degree(next) <= MAX_BORDER_DEGREE)
            .map(|next| (Some(node), next))
    })
    .map(|(_, node)| node)
    .take(side)
    .collect()
}

fn neighbor_below(graph: &Graph, placed: &[bool], above: Node) -> Node {
    graph
        .neighbors(above)
        .iter()
        .copied()
        .find(|&neighbor| !placed[neighbor])
        .expect("every cell above has exactly one unplaced neighbor below it")
}
