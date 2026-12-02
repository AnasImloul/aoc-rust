use std::collections::{BinaryHeap, HashMap};
use utils::*;

day!(parse, part1, part2);

#[derive(Clone, Copy)]
enum Frequency {
    Most,
    Least,
}

fn parse(input: &str) -> Vec<i64> {
    parse::parsed(input)
}

fn part1(nums: &[i64]) -> i64 {
    product_by_frequency(nums, 3, Frequency::Most)
}

fn part2(nums: &[i64]) -> i64 {
    product_by_frequency(nums, 3, Frequency::Least)
}

fn build_counter(nums: &[i64]) -> HashMap<i64, u32> {
    let mut counter = HashMap::new();
    nums.iter()
        .for_each(|n| *counter.entry(*n).or_insert(0) += 1);
    counter
}

fn pick_by_frequency(counter: &HashMap<i64, u32>, k: usize, which: Frequency) -> Vec<i64> {
    let key = |count: u32| match which {
        Frequency::Most => -i64::from(count),
        Frequency::Least => i64::from(count),
    };

    let mut heap = BinaryHeap::new();
    counter.iter().for_each(|(&n, &count)| {
        heap.push((key(count), n));
        if heap.len() > k {
            heap.pop();
        }
    });

    heap.into_iter().map(|(_, n)| n).collect()
}

fn product_by_frequency(nums: &[i64], k: usize, which: Frequency) -> i64 {
    pick_by_frequency(&build_counter(nums), k, which)
        .into_iter()
        .product()
}
