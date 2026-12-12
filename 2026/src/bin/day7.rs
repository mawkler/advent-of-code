use aoc::Coordinate;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i64},
    sequence::separated_pair,
};

static SHOVEL: &str = "SHOVEL";

#[derive(Debug, PartialEq, Eq)]
enum Instruction<'a> {
    Absolute(&'a str, Coordinate),
    Relative(&'a str, Coordinate, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn target(&self) -> &str {
        match self {
            Self::Absolute(location, _) => location,
            Self::Relative(location, _, _) => location,
            Self::Between(_, location, _) => location,
        }
    }
}

struct Instructions<'a>(Vec<Instruction<'a>>);

impl<'a> From<&'a str> for Instructions<'a> {
    fn from(value: &'a str) -> Self {
        let instructions = value.lines().map(|line| line.into()).collect();
        Instructions(instructions)
    }
}

impl<'a> Instructions<'a> {
    pub fn find_coordinate(&self, location: &str) -> Coordinate {
        // Just pick the first one
        dbg!(&location);
        match self.get(location).next().unwrap() {
            Instruction::Absolute(_, coordinate) => *coordinate,
            Instruction::Relative(_, vector, to_location) => {
                self.find_coordinate(to_location) + *vector
            }
            Instruction::Between(left, _, right) => {
                let (left, right) = (self.find_coordinate(left), self.find_coordinate(right));
                left.midpoint(right)
            }
        }
    }

    fn get(&'_ self, location: &'a str) -> impl Iterator<Item = &'_ Instruction<'_>> {
        self.0
            .iter()
            .filter(move |instruction| instruction.target() == location)
    }
}

impl<'a> From<&'a str> for Instruction<'a> {
    fn from(value: &'a str) -> Self {
        let (_, instruction) = alt((absolute, relative, between)).parse(value).unwrap();
        instruction
    }
}

fn vector(input: &str) -> IResult<&str, (i64, i64)> {
    separated_pair(i64, char(','), i64).parse(input)
}

fn absolute(input: &str) -> IResult<&str, Instruction<'_>> {
    separated_pair(alpha1, tag(" is at "), vector)
        .map(|(location, coordinate)| Instruction::Absolute(location, coordinate.into()))
        .parse(input)
}

fn relative(input: &str) -> IResult<&str, Instruction<'_>> {
    (alpha1, tag(" is "), vector, tag(" from "), alpha1)
        .map(|(a, _, offset, _, b)| Instruction::Relative(a, offset.into(), b))
        .parse(input)
}

fn between(input: &str) -> IResult<&str, Instruction<'_>> {
    (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1)
        .map(|(a, _, b, _, c)| Instruction::Between(b, a, c))
        .parse(input)
}

fn main() {
    let input = include_str!("../../input/day7").trim_end();

    let instructions: Instructions = input.into();
    // let shovel = instructions.find_coordinate(SHOVEL);

    // println!("Part 1: {shovel}");

    let x = instructions.find_coordinate("X");
    dbg!(&x);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vector() {
        let (rest, output) = vector("-91,+60").unwrap();

        assert_eq!("", rest);
        assert_eq!(output, (-91, 60));
    }

    #[test]
    fn parses_absolute_position() {
        let (rest, output) = absolute("A is at 10606,13707").unwrap();

        assert_eq!("", rest);
        assert_eq!(output, Instruction::Absolute("A", Coordinate(10606, 13707)));
    }

    #[test]
    fn parses_relative_position() {
        let (rest, output) = relative("B is +17,-161 from A").unwrap();

        assert_eq!("", rest);
        assert_eq!(
            output,
            Instruction::Relative("B", Coordinate(17, -161), "A")
        );
    }

    #[test]
    fn parses_between() {
        let (rest, output) = between("SHOVEL is between F and C").unwrap();

        assert_eq!("", rest);
        assert_eq!(output, Instruction::Between("F", "SHOVEL", "C"));
    }

    #[test]
    fn finds_shovel() {
        let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        let instructions: Instructions = input.into();

        assert_eq!(
            instructions.find_coordinate(SHOVEL),
            Coordinate(10185, 13797)
        );
    }
}
