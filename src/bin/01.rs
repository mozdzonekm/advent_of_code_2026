use itertools::Itertools;

use crate::Order::{First, Last};

advent_of_code::solution!(1);

enum Order {
    First,
    Last,
}

struct Take {
    n: usize,
    order: Order,
}

fn find_commmon_elements(numbers: &[u64], take: Take) -> Vec<u64> {
    numbers
        .iter()
        .counts()
        .iter()
        .k_largest_by(take.n, |(_, size_a), (_, size_b)| match take.order {
            First => size_a.cmp(size_b),
            Last => size_b.cmp(size_a),
        })
        .map(|(&elem, _)| elem)
        .copied()
        .collect()
}

fn parse_input(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let numbers = parse_input(input);
    let result = find_commmon_elements(
        &numbers,
        Take {
            n: 3,
            order: Order::First,
        },
    )
    .iter()
    .product();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers = parse_input(input);
    let result = find_commmon_elements(
        &numbers,
        Take {
            n: 3,
            order: Order::Last,
        },
    )
    .iter()
    .product();
    Some(result)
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
