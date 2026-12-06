use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, usize},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Clone, Debug, PartialEq)]
enum Button {
    Amend(usize),
    Mult(usize),
    Div(usize),
    Replace { number: usize, with: usize },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, number: usize) -> usize {
        match self {
            Self::Amend(n) => format!("{number}{n}").parse().expect("is numeric"),
            Self::Mult(n) => number * n,
            Self::Div(n) => number / n,
            Self::Replace { number: n, with } => number
                .to_string()
                .replace(&n.to_string(), &with.to_string())
                .parse()
                .expect("is numeric"),
            Self::Octal => format!("{number:o}").parse().expect("is numeric"),
            Self::Backspace => number / 10,
        }
    }
}

fn parse_buttons(input: &str) -> IResult<&str, Vec<Button>> {
    let amend = usize.map(Button::Amend);
    let mult = preceded(char('*'), usize).map(Button::Mult);
    let div = preceded(char('/'), usize).map(Button::Div);
    let replace = separated_pair(usize, tag("->"), usize)
        .map(|(number, with)| Button::Replace { number, with });
    let octal = tag("oct").map(|_| Button::Octal);
    let backspace = tag("bksp").map(|_| Button::Backspace);

    let buttons = alt((mult, div, replace, octal, backspace, amend));
    separated_list0(char(' '), delimited(char('['), buttons, char(']'))).parse(input)
}

fn apply_buttons(buttons: &[Button]) -> usize {
    buttons
        .iter()
        .fold(0, |number, button| button.apply(number))
}

fn apply_buttons2(buttons: &[Button]) -> usize {
    buttons.iter().fold(0, |number, button| {
        let result = button.apply(number);
        if result > 9999 { number } else { result }
    })
}

fn reachable_numbers(input: &str) -> impl Iterator<Item = usize> {
    let (rest, buttons) = parse_buttons(input).unwrap();
    assert_eq!("", rest);

    let presses = 3;
    repeat_n(buttons, presses)
        .multi_cartesian_product()
        .map(|buttons| apply_buttons(&buttons))
        .sorted()
        .dedup()
}

fn reachable_numbers2(input: &str) -> impl Iterator<Item = usize> {
    let (rest, buttons) = parse_buttons(input).unwrap();
    assert_eq!("", rest);

    let length = buttons.len();
    repeat_n(buttons, length)
        .multi_cartesian_product()
        .map(|buttons| apply_buttons2(&buttons))
        .sorted()
        .dedup()
}

fn main() {
    // let input = include_str!("../../input/day5").trim_end();
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    // let sum: usize = reachable_numbers(input).sum();

    // println!("Part 1: {sum}");

    let sum: usize = reachable_numbers2(input).sum();
    println!("Part 2: {sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let input = "[5] [*6] [1->9] [oct] [/3] [3] [*7] [bksp] [0->9]";

        let (rest, output) = parse_buttons(input).unwrap();
        assert_eq!("", rest);

        use Button::*;
        let expected = vec![
            Amend(5),
            Mult(6),
            Replace { number: 1, with: 9 },
            Octal,
            Div(3),
            Amend(3),
            Mult(7),
            Backspace,
            Replace { number: 0, with: 9 },
        ];

        assert_eq!(output, expected);
    }

    #[test]
    fn applies_replace() {
        let button = Button::Replace { number: 1, with: 9 };

        assert_eq!(button.apply(121), 929);
        assert_eq!(button.apply(345), 345);
    }

    #[test]
    fn applies_each_variant() {
        use Button::*;

        // (button, input, expected output)
        let cases = [
            (Amend(5), 10, 105),
            (Mult(6), 7, 42),
            (Replace { number: 1, with: 9 }, 121, 929),
            (Octal, 64, 100),
            (Div(3), 10, 3),
            (Backspace, 123, 12),
            (Backspace, 0, 0),
            (Backspace, 1, 0),
        ];

        for (button, input, expected) in cases {
            assert_eq!(button.apply(input), expected, "{button:?} on {input}");
        }
    }

    #[test]
    fn applies_sequence() {
        let (rest, buttons) = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();

        assert_eq!("", rest);
        assert_eq!(apply_buttons(&buttons), 5);
    }

    #[test]
    fn reaches_numbers() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let (_, buttons) = parse_buttons("[9] [/2] [*9]").unwrap();
        assert_eq!(apply_buttons(&buttons), 36);

        let reachable = reachable_numbers(input).collect_vec();
        let expected = vec![
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
        ];
        assert_eq!(reachable, expected);
    }
}
