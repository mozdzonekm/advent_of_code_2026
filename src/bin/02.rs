use itertools::Itertools;
use std::ops::Sub;

advent_of_code::solution!(2);

const NUM_COLORS: usize = 6;

fn position(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(r"Unknown color '{}'", color),
    }
}

fn distance(current: char, next: char) -> usize {
    let pos_current = position(current);
    let pos_next = position(next);
    if pos_next > pos_current {
        pos_next.sub(pos_current)
    } else {
        (pos_next + NUM_COLORS).sub(pos_current)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let program: Vec<char> = input.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    let first_step = distance('r', program[0]) as u64;
    let result = program
        .iter()
        .tuple_windows()
        .map(|(&current, &next)| distance(current, next))
        .sum::<usize>() as u64;
    Some(first_step + result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut program: Vec<char> = input.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    program.sort_unstable_by_key(|&a| match a {
        'r' => 0,
        _ => NUM_COLORS - position(a),
    });
    let first_step = distance('r', program[0]) as u64;
    let result = program
        .iter()
        .tuple_windows()
        .map(|(&current, &next)| distance(current, next))
        .sum::<usize>() as u64;
    Some(first_step + result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case('r', 'o', 1)]
    #[case('o', 'b', 3)]
    #[case('b', 'b', 6)]
    #[case('b', 'v', 1)]
    #[case('v', 'b', 5)]
    fn test_distance(#[case] current: char, #[case] next: char, #[case] expected: usize) {
        assert_eq!(distance(current, next), expected);
    }

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_one(#[case] program: &str, #[case] expected: u64) {
        let result = part_one(program);
        assert_eq!(result, Some(expected));
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part_two(#[case] program: &str, #[case] expected: u64) {
        let result = part_two(program);
        assert_eq!(result, Some(expected));
    }
}
