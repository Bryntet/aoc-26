use itertools::Itertools;
use std::collections::HashMap;

advent_of_code::solution!(1);

fn get_sorted_nums(input: &str) -> impl DoubleEndedIterator<Item = u64> {
    let mut map = HashMap::with_capacity(500);
    input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .for_each(|num| {
            *map.entry(num).or_insert(0u64) += 1;
        });
    map.into_iter()
        .sorted_unstable_by_key(|(_, occurrences)| *occurrences)
        .map(|(num, _)| num)
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(get_sorted_nums(input).rev().take(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(get_sorted_nums(input).take(3).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
