use itertools::Itertools;
use std::collections::HashMap;

fn main() {
    let input = include_str!("../../input/day1");

    let sorted_ids = input
        .split_whitespace()
        .map(|id| id.parse().expect("is numeric"))
        .sorted();

    let id_count_map: HashMap<_, _> = sorted_ids
        .chunk_by(|&id| id)
        .into_iter()
        .map(|(id, ids)| (id, ids.count()))
        .collect();

    let three_most_common = id_count_map
        .iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .collect_vec();

    let product: u32 = three_most_common.iter().map(|&(id, _)| id).product();

    println!("Part 1: {product}");
}
