use itertools::Itertools;
use std::collections::HashMap;

fn id_count_map(input: &str) -> HashMap<u32, usize> {
    let sorted_ids = input
        .split_whitespace()
        .map(|id| id.parse().expect("is numeric"))
        .sorted();

    sorted_ids
        .chunk_by(|&id| id)
        .into_iter()
        .map(|(id, ids)| (id, ids.count()))
        .collect()
}

// Part 1
fn three_most_common_product(id_count_map: HashMap<u32, usize>) -> u32 {
    let three_most_common = id_count_map
        .iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .collect_vec();

    three_most_common.iter().map(|&(id, _)| id).product()
}

// Part 2
fn three_least_common_product(id_count_map: HashMap<u32, usize>) -> u32 {
    let three_most_common = id_count_map
        .iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .collect_vec();

    three_most_common.iter().map(|&(id, _)| id).product()
}

fn main() {
    let input = include_str!("../../input/day1");
    let id_count_map = id_count_map(input);

    let product1 = three_most_common_product(id_count_map.clone());
    let product2 = three_least_common_product(id_count_map);

    println!("Part 1: {product1}");
    println!("Part 2: {product2}");
}
