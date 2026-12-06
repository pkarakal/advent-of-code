use common::{Answer, Solution};
use std::collections::HashSet;

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy, Ord, PartialOrd)]
pub enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

pub struct Day5;

impl Solution for Day5 {
    fn name(&self) -> String {
        "Day 5".into()
    }
    fn part_one(&self, input: &str) -> Answer {
        solve(&parse(input), Some(3), None).into()
    }

    fn part_two(&self, input: &str) -> Answer {
        solve(&parse(input), None, Some(10_000)).into()
    }
}

fn solve(buttons: &[Button], num_press: Option<u64>, limit: Option<u64>) -> u64 {
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..num_press.unwrap_or(u64::MAX) {
        if frontier.is_empty() {
            break;
        }

        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().map(move |&button| press(value, button)))
            .filter(|&next_value| limit.is_none_or(|limit| next_value < limit))
            .filter(|&next_value| seen.insert(next_value))
            .collect();
    }

    seen.iter().sum()
}

fn press(value: u64, button: Button) -> u64 {
    match button {
        Button::Mul(n) => value * n,
        Button::Div(n) => value / n,
        Button::Replace(from, to) => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Button::Bksp => value / 10,
        Button::Oct => format!("{:o}", value).parse().unwrap(),
        Button::Append(n) => value * 10u64.pow(n.to_string().len() as u32) + n,
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|tok| {
            let s = tok.trim_matches(['[', ']']);
            if let Some((a, b)) = s.split_once("->") {
                Button::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else if let Some(n) = s.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = s.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else {
                match s {
                    "oct" => Button::Oct,
                    "bksp" => Button::Bksp,
                    _ => Button::Append(s.parse().unwrap()),
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod test {
    use crate::day_5::{press, Button, Day5};
    use common::Solution;

    const CASE_A: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_one() {
        assert_eq!(Day5.part_one(CASE_A), 4268u64.into())
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day5.part_two(CASE_A), 35332647u64.into())
    }

    #[test]
    fn test_press() {
        assert_eq!(press(1234, Button::Append(5)), 12345);
        assert_eq!(press(1234, Button::Mul(5)), 6170);
        assert_eq!(press(1234, Button::Div(5)), 246);
        assert_eq!(press(1234, Button::Replace(3, 5)), 1254);
        assert_eq!(press(1234, Button::Oct), 2322);
        assert_eq!(press(1234, Button::Bksp), 123);
        assert_eq!(press(3, Button::Append(12)), 312);
    }
}
