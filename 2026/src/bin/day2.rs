use itertools::Itertools;

// Part 1
fn calculate_distance(input: &str) -> usize {
    // `.skip(1)` because the robot already starts on the first `r`
    let mut colors = "roygbv".chars().cycle().skip(1);

    let steps_to_color = |instruction| {
        colors
            .by_ref()
            .take_while_inclusive(|&color| color != instruction)
            .count()
    };

    input.chars().map(steps_to_color).sum()
}

fn main() {
    let input = include_str!("../../input/day2").trim_end();

    let distance = calculate_distance(input);

    println!("Part 1: {distance}")
}
