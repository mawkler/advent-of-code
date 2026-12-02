use itertools::Itertools;
use strum::EnumString;

// Part 1
fn calculate_distance(instructions: impl Iterator<Item = Color>) -> usize {
    // `.skip(1)` because the robot already starts on the first `r`
    let mut colors = "roygbv".chars().map(Color::from).cycle().skip(1);

    let steps_to_color = |instruction| {
        colors
            .by_ref()
            .take_while_inclusive(|color| color != &instruction)
            .count()
    };

    instructions.map(steps_to_color).sum()
}

// Part 2
#[derive(Ord, PartialOrd, Eq, PartialEq, EnumString)]
#[strum(serialize_all = "lowercase")]
enum Color {
    O,
    Y,
    G,
    B,
    V,
    R,
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        c.to_string().parse().expect("invalid color")
    }
}

fn main() {
    let input = include_str!("../../input/day2").trim_end();
    let instructions = input.chars().map(Color::from);

    let distance = calculate_distance(instructions.clone());
    println!("Part 1: {distance}");

    let optimal_distance = calculate_distance(instructions.sorted().rev());
    println!("Part 2: {optimal_distance}");
}
