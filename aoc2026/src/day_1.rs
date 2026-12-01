use common::{Answer, Solution};
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

pub struct Day1;

impl Solution for Day1 {
    fn name(&self) -> String {
        "Day 1".into()
    }
    fn part_one(&self, input: &str) -> Answer {
        // product_of_top3(input, |&(_, c)| std::cmp::Reverse(c)).into()
        product_of_first3_heap(input, |c| c).into()
    }
    fn part_two(&self, input: &str) -> Answer {
        // product_of_top3(input, |&(_, c)| c).into()
        product_of_first3_heap(input, Reverse).into()
    }
}

fn parse(input: &str) -> HashMap<u64, usize> {
    input
        .lines()
        .map(|l| l.trim().parse::<u64>().unwrap())
        .counts()
}

// fn product_of_top3<K: Ord>(input: &str, key: impl FnMut(&(u64, usize)) -> K) -> u64 {
//     parse(input)
//         .into_iter()
//         .sorted_by_key(key)
//         .take(3)
//         .map(|(id, _)| id)
//         .product()
// }

fn product_of_first3_heap<K: Ord>(input: &str, key: impl Fn(usize) -> K) -> u64 {
    let mut heap: BinaryHeap<(K, u64)> = parse(input)
        .into_iter()
        .map(|(id, c)| (key(c), id))
        .collect();

    std::iter::from_fn(|| heap.pop())
        .take(3)
        .map(|(_, id)| id)
        .product()
}

#[cfg(test)]
mod test {
    use crate::day_1::Day1;
    use common::Solution;

    const CASE_A: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    #[test]
    fn test_part_one() {
        assert_eq!(Day1.part_one(CASE_A), 186276u64.into())
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day1.part_two(CASE_A), 193050u64.into())
    }
}
