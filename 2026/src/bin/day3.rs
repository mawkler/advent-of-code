use itertools::{Itertools, iproduct};

type Coordinate = (usize, usize);

struct Matrix {
    matrix: String,
    size: usize,
}

impl Matrix {
    pub fn new(matrix: String) -> Self {
        let rows = matrix.lines();
        let width = rows.clone().next().unwrap().len();
        let height = rows.count();
        assert_eq!(width, height);

        Matrix {
            matrix,
            size: width,
        }
    }

    // Part 1
    pub fn count_squares(&self) -> usize {
        (0..self.size - 1)
            .map(|y| {
                (0..self.size - 1)
                    .map(|x| self.count_squares_from((x, y)))
                    .sum::<usize>()
            })
            .sum()
    }

    fn get(&self, x: usize, y: usize) -> char {
        self.matrix.lines().nth(y).unwrap().chars().nth(x).unwrap()
    }

    fn is_tree(&self, (x, y): Coordinate) -> bool {
        self.get(x, y) == '#'
    }

    fn is_square(&self, (x1, y1): Coordinate, (x2, y2): Coordinate) -> bool {
        let mut corners = iproduct!([x1, x2], [y1, y2]);
        assert_eq!(corners.try_len(), Ok(4));

        corners.all(|c| self.is_tree(c))
    }

    fn count_squares_from(&self, (x1, y1): Coordinate) -> usize {
        (1..self.size - x1)
            .filter(|offset| {
                let (x2, y2) = (x1 + offset, y1 + offset);
                if [x1, y1, x2, y2].iter().any(|&c| c >= self.size) {
                    return false;
                }

                self.is_square((x1, y1), (x2, y2))
            })
            .count()
    }
}

fn main() {
    let input = include_str!("../../input/day3").trim_end();

    let n_squares = Matrix::new(input.to_string()).count_squares();

    println!("Part 1: {n_squares}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_squares() {
        let input = "
#####
#####
#####
#####
#####"
            .trim_start();
        let matrix = Matrix::new(input.to_string());

        assert_eq!(matrix.count_squares(), 30);
    }
}
