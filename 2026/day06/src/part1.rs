use crate::graph::{corners, Graph};
use crate::unfold::unfold;

pub fn part1(graph: &Graph) -> usize {
    let root = corners(graph).next().expect("graph has no corners");
    let side = graph.len().isqrt() as i32;
    let center = (side / 2, side / 2);

    unfold(graph, root)
        .into_iter()
        .find_map(|(node, position)| (position == center).then_some(node))
        .expect("no node at the center of the grid") as usize
}
