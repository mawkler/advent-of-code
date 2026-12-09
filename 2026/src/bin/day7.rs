use std::ops::{Add, Div, Sub};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i32},
    sequence::separated_pair,
};

static SHOVEL: &'static str = "SHOVEL";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Coordinate(i32, i32);

impl From<(i32, i32)> for Coordinate {
    fn from((x, y): (i32, i32)) -> Self {
        Coordinate(x, y)
    }
}

impl Add for Coordinate {
    type Output = Coordinate;

    fn add(self, rhs: Self) -> Self::Output {
        Coordinate(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Div for Coordinate {
    type Output;

    fn div(self, rhs: Self) -> Self::Output {
        todo!()
    }
}

struct Location<'a> {
    name: &'a str,
    coordinate: Coordinate,
}

#[derive(Debug, PartialEq, Eq)]
enum Instruction<'a> {
    Absolute(&'a str, Coordinate),
    Relative(&'a str, Coordinate, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn apply(&self) -> Location<'_> {
        match self {
            Self::Absolute(location, coordinate) => Location {
                name: location,
                coordinate: *coordinate,
            },
            Self::Relative(from_location, vector, to_location) => todo!(),
            Self::Between(left, middle, right) => todo!(),
        }
    }

    fn target(&self) -> &str {
        match self {
            Self::Absolute(location, _) => location,
            Self::Relative(location, _, _) => location,
            Self::Between(location, _, _) => location,
        }
    }
}

struct Instructions<'a>(Vec<Instruction<'a>>);

impl<'a> Instructions<'a> {
    // TODO: turn into method
    // let instruction: Vec<Instruction> = input.lines().map(Instruction::from).collect();

    fn find_shovel(&self) {
        let mut instructions = self.0.iter();
        let shovel = instructions
            .find(|instruction| instruction.target() == SHOVEL)
            .expect("has shovel");

        // match shovel {}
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

fn vector(input: &str) -> IResult<&str, (i32, i32)> {
    separated_pair(i32, char(','), i32).parse(input)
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

// A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C  <--
// F is at 9960,13817
// D is between E and B

fn main() {}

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
}
