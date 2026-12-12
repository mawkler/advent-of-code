use std::str::FromStr;

use anyhow::Context;
use itertools::Itertools;

struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl Password {
    pub fn find(&self) -> String {
        self.find_aux(self.seed.clone(), 1)
    }

    fn find_aux(&self, seed: String, n: usize) -> String {
        if seed.len() >= self.start - 1 + self.length {
            return seed;
        }

        let suffix: String = seed[n - 1..n - 1 + n].chars().rev().collect();
        self.find_aux(format!("{seed}{suffix}"), n + 1)
    }
}

impl FromStr for Password {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (seed, start, length) = s.lines().collect_tuple().context("expected three lines")?;
        let seed = seed
            .strip_prefix("Seed: ")
            .context("expected seed")?
            .to_string();
        let start: usize = start
            .strip_prefix("Password start: ")
            .context("expected password start")?
            .parse()
            .context("invalid password start")?;
        let length: usize = length
            .strip_prefix("Password length: ")
            .context("expected password length")?
            .parse()
            .context("invalid password length")?;

        Ok(Password {
            seed,
            start,
            length,
        })
    }
}

fn main() {
    let input = include_str!("../../input/day8").trim_end();

    let password = Password::from_str(input).unwrap().find();

    println!("Part 1: {password}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_password() {
        let input = "\
Seed: abcde
Password start: 60
Password length: 8";

        let password: Password = input.parse().unwrap();
        let Password {
            seed,
            start,
            length,
        } = &password;
        let sequence = password.find_aux(seed.to_string(), 1);

        assert_eq!(&sequence[start - 1..start - 1 + length], "dceacbed");
    }
}
