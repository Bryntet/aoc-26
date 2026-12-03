use itertools::Itertools;
use std::collections::HashSet;

advent_of_code::solution!(3);

#[derive(Debug)]
struct Grid<const DIAMETER: usize> {
    points: [[bool; DIAMETER]; DIAMETER],
}

impl<const DIAMETER: usize> Grid<DIAMETER> {
    fn new(input: &str) -> Self {
        Grid {
            points: input
                .lines()
                .map(|l| {
                    l.trim()
                        .chars()
                        .map(|c| match c {
                            '#' => true,
                            '.' => false,
                            _ => unreachable!(),
                        })
                        .collect_array()
                        .unwrap()
                })
                .collect_array()
                .unwrap(),
        }
    }

    fn horizontal_points(&self, x: usize, y: usize) -> Vec<usize> {
        (x + 1..=DIAMETER)
            .filter(|x| self.point_at(*x, y))
            .map(|point| point - x)
            .collect()
    }

    fn vertical_points(&self, x: usize, y: usize) -> Vec<usize> {
        (y..=DIAMETER)
            .filter(|y| self.point_at(x, *y))
            .map(|point| point - y)
            .collect()
    }

    fn point_at(&self, x: usize, y: usize) -> bool {
        self.points
            .get(y)
            .and_then(|row| row.get(x))
            .is_some_and(|point| *point)
    }

    fn all_aligned(&mut self, x: usize, y: usize) -> usize {
        let horizontal = self.horizontal_points(x, y);
        let vertical = self.vertical_points(x, y);
        let mut count = 0;
        horizontal.iter().for_each(|point| {
            if vertical.contains(point) && self.point_at(x + point, y + point) && *point != 0 {
                count += 1;
            }
        });

        count
    }
    fn all_squares(&mut self) -> usize {
        (0..=DIAMETER)
            .into_iter()
            .map(|y| {
                (0..=DIAMETER)
                    .into_iter()
                    .filter_map(|x| self.point_at(x, y).then(|| self.all_aligned(x, y)))
                    .sum::<usize>()
            })
            .sum()
    }
}

fn part_one_with_grid<const DIAMETER: usize>(input: &str) -> usize {
    let mut grid = Grid::<DIAMETER>::new(input.trim());
    grid.all_squares()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(part_one_with_grid::<141>(input) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    const EXAMPLE_2: &str = r#"#####
#####
#####
#####
#####"#;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one_with_grid::<5>(EXAMPLE_1), 5);
        assert_eq!(part_one_with_grid::<5>(EXAMPLE_2), 30);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
