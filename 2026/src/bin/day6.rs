use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display},
    str::FromStr,
};

type Lights = HashSet<Id>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
struct Id(usize);

impl Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Grid(HashMap<Id, HashSet<Id>>);

impl Grid {
    pub fn find_center_light(self) -> Id {
        if self.0.len() <= 1 {
            return self.0.into_keys().next().expect("has one light left");
        }

        self.with_edges_trimmed().find_center_light()
    }

    fn with_edges_trimmed(self) -> Grid {
        let edges: Lights = self
            .0
            .iter()
            .filter(|(_, neighbours)| neighbours.len() < 4)
            .map(|(&id, _)| id)
            .collect();

        let trimmed_grid = self
            .0
            .into_iter()
            .filter(|(id, _)| !edges.contains(id))
            .map(|(id, neighbours)| (id, &neighbours - &edges))
            .collect();
        Grid(trimmed_grid)
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (id, neighbours) in &self.0 {
            let neighbours = neighbours.iter().map(|n| n.0).sorted().join(", ");
            writeln!(f, "{}: {}", id.0, neighbours)?;
        }
        Ok(())
    }
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lights = s
            .lines()
            .map(parse_light)
            .flat_map(|(id, neighbours)| {
                neighbours
                    .into_iter()
                    .flat_map(move |neighbour| [(id, neighbour), (neighbour, id)])
            })
            .fold(HashMap::<Id, Lights>::new(), |mut lights, (a, b)| {
                lights.entry(a).or_default().insert(b);
                lights
            });

        if lights.values().any(|ids| ids.len() > 4) {
            return Err(());
        }

        Ok(Grid(lights))
    }
}

fn parse_light(input: &str) -> (Id, Lights) {
    let (id, neighbour_ids) = input.split_once('-').unwrap();
    let id: usize = id.parse().unwrap();
    let ids = neighbour_ids
        .split(',')
        .map(|id| id.parse::<usize>().unwrap())
        .map(Id);

    (Id(id), ids.collect())
}

fn main() {
    let input = include_str!("../../input/day6").trim_end();

    let grid: Grid = input.parse().unwrap();

    println!("Part 1: {}", grid.find_center_light());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_light() {
        let (id, ids) = parse_light("6-9,8");

        assert_eq!(id, Id(6));
        assert_eq!(ids, HashSet::from_iter(vec![Id(9), Id(8)]));
    }

    #[test]
    fn trims_edges() {
        let input = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        .trim_start();

        let grid: Grid = input.parse().unwrap();
        let expected = Grid(HashMap::from([(Id(6), HashSet::new())]));
        assert_eq!(grid.with_edges_trimmed(), expected);
    }
}
