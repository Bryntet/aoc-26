use itertools::Itertools;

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

    fn horizontal_points(&self, x: usize, y: usize, rotation: usize) -> Vec<usize> {
        (x + 1..=DIAMETER)
            .into_iter()
            .map(|x| (x, (y + rotation)))
            .filter(|(x, y)| self.point_at(*x, *y))
            .map(|(point, _)| point - x)
            .collect()
    }

    fn vertical_points(&self, x: usize, y: usize, rotation: usize) -> Vec<usize> {
        let Some(col) = x.checked_sub(rotation) else {
            return vec![];
        };
        (y + 1..DIAMETER)
            .map(|y| (col, y))
            .filter(|(x, y)| self.point_at(*x, *y))
            .map(|(_, point)| point - y)
            .collect()
    }

    fn point_at(&self, x: usize, y: usize) -> bool {
        self.points
            .get(y)
            .and_then(|row| row.get(x))
            .is_some_and(|point| *point)
    }

    fn all_aligned(&mut self, x: usize, y: usize, rotation: usize) -> usize {
        let horizontal = self.horizontal_points(x, y, rotation);
        let vertical = self.vertical_points(x, y, rotation);

        let mut count = 0;
        horizontal.iter().for_each(|point| {
            if vertical.contains(point)
                && let Some(x) = (x + point).checked_sub(rotation)
                && self.point_at(x, y + point + rotation)
                && (*point != 0 || rotation != 0)
            {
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
                    .filter_map(|x| self.point_at(x, y).then(|| self.all_aligned(x, y, 0)))
                    .sum::<usize>()
            })
            .sum()
    }

    fn all_squares_rotated(&mut self) -> usize {
        (0..=DIAMETER)
            .into_iter()
            .map(|rotation| {
                (0..=DIAMETER)
                    .into_iter()
                    .map(|y| {
                        (0..=DIAMETER)
                            .into_iter()
                            .filter_map(|x| {
                                self.point_at(x, y)
                                    .then(|| self.all_aligned(x, y, rotation))
                            })
                            .sum::<usize>()
                    })
                    .sum::<usize>()
            })
            .sum()
    }
}

fn part_one_with_grid<const DIAMETER: usize>(input: &str) -> usize {
    let mut grid = Grid::<DIAMETER>::new(input.trim());
    grid.all_squares()
}

fn part_two_with_grid<const DIAMETER: usize>(input: &str) -> usize {
    let mut grid = Grid::<DIAMETER>::new(input.trim());
    grid.all_squares_rotated()
}
pub fn part_one(input: &str) -> Option<u64> {
    Some(part_one_with_grid::<141>(input) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(part_two_with_grid::<141>(input) as u64)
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

    const EXAMPLE_3: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    const EXAMPLE_4: &str = r#"#######
#######
#######
#######
#######
#######
#######"#;

    const EXAMPLE_5: &str = r#"
.#...
....#
.....
#....
...#."#;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one_with_grid::<5>(EXAMPLE_1), 5);
        assert_eq!(part_one_with_grid::<5>(EXAMPLE_2), 30);
    }

    #[test]
    fn test_part_two() {
        // assert_eq!(part_two_with_grid::<5>(EXAMPLE_1), 6);
        assert_eq!(part_two_with_grid::<5>(EXAMPLE_5), 1);
        assert_eq!(part_two_with_grid::<5>(EXAMPLE_3), 5);

        assert_eq!(part_two_with_grid::<7>(EXAMPLE_4), 196);
    }
}
