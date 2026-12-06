use std::collections::HashMap;

use crate::graph::{corners, Graph, Node};
use crate::unfold::{translate, unfold, Point};

const REQUIRED_POSITIONS: [(Node, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const QUERIED_NODE: Node = 2026;

const SYMMETRIES: [fn(Point) -> Point; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (-y, x),
    |(x, y)| (-x, -y),
    |(x, y)| (y, -x),
    |(x, y)| (-x, y),
    |(x, y)| (x, -y),
    |(x, y)| (y, x),
    |(x, y)| (-y, -x),
];

fn placement(
    unfolded: &HashMap<Node, Point>,
    symmetry: fn(Point) -> Point,
) -> impl Fn(Node) -> Point + '_ {
    let transformed = move |node: Node| symmetry(unfolded[&node]);
    let (anchor, anchor_target) = REQUIRED_POSITIONS[0];
    let (anchor_x, anchor_y) = transformed(anchor);
    let shift = (anchor_target.0 - anchor_x, anchor_target.1 - anchor_y);

    move |node| translate(transformed(node), shift)
}

fn position_of(graph: &Graph, node: Node) -> Option<Point> {
    let root = corners(graph).next()?;
    let unfolded = unfold(graph, root);

    SYMMETRIES.iter().find_map(|&symmetry| {
        let place = placement(&unfolded, symmetry);
        REQUIRED_POSITIONS
            .iter()
            .all(|&(node, required)| place(node) == required)
            .then(|| place(node))
    })
}

pub fn part2(graph: &Graph) -> String {
    let (x, y) =
        position_of(graph, QUERIED_NODE).expect("no layout satisfies the required positions");
    format!("{x},{y}")
}
