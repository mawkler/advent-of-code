use itertools::Itertools;

const COLORS: &str = "roygbv";

fn reproduces(instructions: &str, barcode: &str) -> bool {
    let mut zip = instructions.chars().cycle().zip(barcode.chars());
    zip.all(|(i, b)| if b == '?' { true } else { i == b })
}

fn shortest_sequence_len(barcode: &str) -> usize {
    (1..=barcode.len())
        .find_map(|n| {
            itertools::repeat_n(COLORS.chars(), n)
                .multi_cartesian_product()
                .find(|p| reproduces(&String::from_iter(p), barcode))
        })
        .unwrap()
        .into_iter()
        .collect::<Vec<_>>()
        .len()
}

fn main() {
    let input = include_str!("../../input/day4").trim_end();

    let total: usize = input.lines().map(shortest_sequence_len).sum();

    println!("Part 1: {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproduces_barcode() {
        let barcode = "o??v???y";
        let instructions = "ovyvo";
        assert!(reproduces(instructions, barcode))
    }

    #[test]
    fn does_not_reproduce_barcode() {
        let barcode = "o??v???y";
        let instructions = "o";
        assert!(!reproduces(instructions, barcode))
    }
}
