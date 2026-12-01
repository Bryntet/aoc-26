use itertools::Itertools;
use std::collections::HashMap;

advent_of_code::solution!(1);

fn get_sorted_nums(input: &str) -> impl DoubleEndedIterator<Item = u64> {
    let mut map = HashMap::new();
    for num in input.lines().map(|l| l.parse::<u64>().unwrap()) {
        map.entry(num).and_modify(|n| *n += 1).or_insert(0usize);
    }

    map.into_iter()
        .sorted_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(a, _)| a)
}

pub fn part_one(input: &str) -> Option<u64> {
    let nums = get_sorted_nums(input).rev();
    Some(nums.take(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let nums = get_sorted_nums(input);
    Some(nums.take(3).product())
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
