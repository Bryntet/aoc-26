use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let program = Program::new(input);

    let mut current_colour = Colour::default();
    let mut distance_travelled = 0;
    for colour in program.0.into_iter() {
        distance_travelled += current_colour.distance(colour);
        current_colour = colour;
    }

    Some(distance_travelled as u64)
}

#[derive(Debug)]
struct Program(Vec<Colour>);

impl Program {
    fn new(input: &str) -> Self {
        Self(input.trim().chars().map(|c| Colour::from_char(c).unwrap()).collect())
    }
}
pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[derive(Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
#[repr(u8)]
enum Colour {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}


impl Colour {
    const fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Colour::Red),
            'o' => Some(Colour::Orange),
            'y' => Some(Colour::Yellow),
            'g' => Some(Colour::Green),
            'b' => Some(Colour::Blue),
            'v' => Some(Colour::Violet),
            _ => None
        }
    }

    const fn distance(&self, to: Colour) -> usize {
        let here = *self as u8;
        let to = to as u8;

        if here > to {
            ((here).abs_diff(5) + to + 1) as usize
        } else if here < to {
            (to - here) as usize
        } else {
            6
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = &advent_of_code::template::read_file("examples", DAY);

        for line in input.lines() {

            let result = dbg!(part_one(line));
        }
        let result = Some(0);
        assert_eq!(result, None);
    }

    #[test]
    fn dist() {
        assert_eq!(Colour::Violet.distance(Colour::Violet), 0);
        assert_eq!(Colour::Red.distance(Colour::Violet), 5);
        // 5, 0
        assert_eq!(Colour::Violet.distance(Colour::Red), 1);
        // 5, 1
        assert_eq!(Colour::Violet.distance(Colour::Orange), 2);
        // 4, 1
        assert_eq!(Colour::Blue.distance(Colour::Orange), 3);
    }
    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
