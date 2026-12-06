use crate::graph::Node;
use crate::grid::{offset_from, shifted_by, Grid, Point};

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

pub fn part2(grid: &Grid) -> String {
    let (anchor, anchor_required) = REQUIRED_POSITIONS[0];
    let anchor_at = grid.position_of(anchor);
    let offset_from_anchor = |node| offset_from(grid.position_of(node), anchor_at);

    let expected_offsets: Vec<(Point, Point)> = REQUIRED_POSITIONS[1..]
        .iter()
        .map(|&(node, required)| {
            (
                offset_from_anchor(node),
                offset_from(required, anchor_required),
            )
        })
        .collect();

    let (x, y) = SYMMETRIES
        .iter()
        .find(|symmetry| {
            expected_offsets
                .iter()
                .all(|&(offset, expected)| symmetry(offset) == expected)
        })
        .map(|symmetry| shifted_by(anchor_required, symmetry(offset_from_anchor(QUERIED_NODE))))
        .expect("no symmetry satisfies the required positions");
    format!("{x},{y}")
}
