use common::{Answer, Solution};
use itertools::Itertools;

#[derive(Copy, Clone, Hash, Eq, PartialEq)]
enum Waipoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

pub struct Day2;

impl Solution for Day2 {
    fn name(&self) -> String {
        "Day 2".into()
    }
    fn part_one(&self, input: &str) -> Answer {
        let waypoints = parse(input);
        waypoints
            .iter()
            .fold((0, 0), |(pos, total), &target| {
                let t = target as u64;
                let d = (t + 6 - pos) % 6;
                (t, total + if d == 0 { 6 } else { d })
            })
            .1
            .into()
    }

    fn part_two(&self, input: &str) -> Answer {
        let mut counts = parse(input.trim()).into_iter().map(|w| w as usize).counts();
        let n: usize = counts.values().sum();
        let mut pos = 0usize;
        let mut total = 0usize;

        for _ in 0..n {
            let d = (1..=6usize)
                .rev()
                .find(|&d| counts.get(&((pos + d) % 6)).is_some_and(|&c| c > 0))
                .unwrap();
            pos = (pos + d) % 6;
            *counts.get_mut(&pos).unwrap() -= 1;
            total += d;
        }
        total.into()
    }
}

fn parse(input: &str) -> Vec<Waipoint> {
    input
        .chars()
        .map(|c| match c {
            'r' => Waipoint::Red,
            'o' => Waipoint::Orange,
            'y' => Waipoint::Yellow,
            'g' => Waipoint::Green,
            'b' => Waipoint::Blue,
            'v' => Waipoint::Violet,
            _ => unreachable!(),
        })
        .collect()
}

#[cfg(test)]
mod test {
    use crate::day_2::Day2;
    use common::Solution;

    const CASE_A: &str = "obbvb";
    const CASE_B: &str = "rybryb";
    #[test]
    fn test_part_one() {
        assert_eq!(Day2.part_one(CASE_A), 16u64.into())
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day2.part_two(CASE_B), 32usize.into())
    }
}
