use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let program = Program::new(input);

    Some(program.compute_whole_distance() as u64)
}

#[derive(Debug)]
struct Program(pub Vec<Colour>);

impl Program {
    fn new(input: &str) -> Self {
        Self(
            input
                .trim()
                .chars()
                .map(|c| Colour::from_char(c).unwrap())
                .collect(),
        )
    }

    fn compute_whole_distance(&self) -> usize {
        let mut current_colour = Colour::default();
        let mut distance_travelled = 0;
        for colour in self.0.iter() {
            distance_travelled += current_colour.distance(*colour);
            current_colour = *colour;
        }
        distance_travelled
    }
}
pub fn part_two(input: &str) -> Option<u64> {
    let program = Program::new(input);

    let mut occurance = HashMap::new();
    let mut colours = Vec::with_capacity(program.0.len());
    for colour in program.0 {
        occurance
            .entry(colour)
            .and_modify(|c| *c += 1)
            .or_insert(1usize);
    }

    add_that_amount(&mut colours, &occurance, Colour::Red);
    add_that_amount(&mut colours, &occurance, Colour::Violet);
    add_that_amount(&mut colours, &occurance, Colour::Blue);
    add_that_amount(&mut colours, &occurance, Colour::Green);
    add_that_amount(&mut colours, &occurance, Colour::Yellow);
    add_that_amount(&mut colours, &occurance, Colour::Orange);

    Some(Program(colours).compute_whole_distance() as u64)
}
fn add_that_amount(instructions: &mut Vec<Colour>, map: &HashMap<Colour, usize>, colour: Colour) {
    let num = map.get(&colour).map(|num| *num).unwrap_or_default();
    instructions.append(&mut vec![colour; num]);
}

#[derive(Default, Clone, Copy, Eq, PartialEq, Hash, Debug, Ord, PartialOrd)]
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
            _ => None,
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
    use itertools::Itertools;

    #[test]
    fn test_part_one() {
        let input = &advent_of_code::template::read_file("examples", DAY);

        for line in input.lines() {
            let result = dbg!(part_one(line));
        }
    }

    fn brute_force(input: &str) -> u64 {
        let things = input
            .chars()
            .permutations(input.len())
            .map(|s| {
                let s = String::from_iter(s.into_iter());
                (part_one(&s), s)
            })
            .collect_vec();
        things
            .into_iter()
            .max_by(|(val, _), (val2, _)| val.unwrap_or_default().cmp(&val2.unwrap_or_default()))
            .and_then(|(val, _)| val)
            .unwrap()
    }

    #[test]
    fn dist() {
        assert_eq!(Colour::Violet.distance(Colour::Violet), 6);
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
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
