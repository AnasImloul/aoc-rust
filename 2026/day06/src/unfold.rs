use std::collections::{HashMap, HashSet};

use crate::graph::{Graph, Node, CORNER_DEGREE};

pub type Point = (i32, i32);

const RIGHT: Point = (1, 0);
const ONE_RING_INWARD: Point = (1, 1);
const MAX_BORDER_DEGREE: usize = 3;

#[derive(Clone, Copy)]
struct RingStart {
    corner: Node,
    right_neighbor: Node,
    origin: Point,
}

#[derive(Clone, Copy)]
struct RingStep {
    previous: Node,
    node: Node,
    position: Point,
    heading: Point,
}

pub fn translate((x, y): Point, (dx, dy): Point) -> Point {
    (x + dx, y + dy)
}

fn turn_clockwise((dx, dy): Point) -> Point {
    (-dy, dx)
}

fn degree_among(graph: &Graph, nodes: &HashSet<Node>, node: Node) -> usize {
    graph[&node].iter().filter(|n| nodes.contains(n)).count()
}

fn trace_ring(graph: &Graph, unplaced: &HashSet<Node>, start: RingStart) -> Vec<(Node, Point)> {
    let is_corner = |node| degree_among(graph, unplaced, node) == CORNER_DEGREE;
    let is_on_border = |node| degree_among(graph, unplaced, node) <= MAX_BORDER_DEGREE;

    let first_step = RingStep {
        previous: start.corner,
        node: start.right_neighbor,
        position: translate(start.origin, RIGHT),
        heading: RIGHT,
    };

    let steps = std::iter::successors(Some(first_step), |step| {
        let heading = if is_corner(step.node) {
            turn_clockwise(step.heading)
        } else {
            step.heading
        };
        let next_node = graph[&step.node]
            .iter()
            .copied()
            .find(|&n| n != step.previous && unplaced.contains(&n) && is_on_border(n))?;

        (next_node != start.corner).then(|| RingStep {
            previous: step.node,
            node: next_node,
            position: translate(step.position, heading),
            heading,
        })
    });

    std::iter::once((start.corner, start.origin))
        .chain(steps.map(|step| (step.node, step.position)))
        .collect()
}

fn inner_ring_start(
    graph: &Graph,
    unplaced: &HashSet<Node>,
    ring: &[(Node, Point)],
    origin: Point,
) -> Option<RingStart> {
    let ring_nodes: HashSet<Node> = ring.iter().map(|&(node, _)| node).collect();
    let inward_neighbor = |node: Node| {
        graph[&node]
            .iter()
            .copied()
            .find(|n| unplaced.contains(n) && !ring_nodes.contains(n))
    };
    let (second_on_ring, third_on_ring) = (ring[1].0, ring[2].0);

    Some(RingStart {
        corner: inward_neighbor(second_on_ring)?,
        right_neighbor: inward_neighbor(third_on_ring)?,
        origin,
    })
}

pub fn unfold(graph: &Graph, root: Node) -> HashMap<Node, Point> {
    let mut unplaced: HashSet<Node> = graph.keys().copied().collect();
    let mut positions = HashMap::new();
    let mut start = RingStart {
        corner: root,
        right_neighbor: graph[&root][0],
        origin: (0, 0),
    };

    loop {
        let ring = trace_ring(graph, &unplaced, start);
        let inner_origin = translate(start.origin, ONE_RING_INWARD);
        let inner_start = inner_ring_start(graph, &unplaced, &ring, inner_origin);

        for &(node, _) in &ring {
            unplaced.remove(&node);
        }
        positions.extend(ring);

        match inner_start {
            Some(inner_start) => start = inner_start,
            None => {
                positions.extend(unplaced.iter().map(|&center| (center, inner_origin)));
                return positions;
            }
        }
    }
}
