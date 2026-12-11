use common::{Answer, Solution};

struct Params<'a> {
    seed: &'a [u8],
    start: usize,
    length: usize,
}

pub struct Day8;

impl Solution for Day8 {
    fn name(&self) -> String {
        "Day 8".into()
    }

    fn part_one(&self, input: &str) -> Answer {
        let p = parse(input);
        password(p.seed, p.start as u64 - 1, p.length).into()
    }

    fn part_two(&self, input: &str) -> Answer {
        let p = parse(input);
        password(p.seed, p.start as u64 + 100_000_000_000_000 - 1, p.length).into()
    }
}

fn letter_at(seed: &[u8], p: u64) -> u8 {
    let l0 = seed.len() as u64;
    let p = std::iter::successors(Some(p), |&p| p.checked_sub(l0).map(source))
        .last()
        .unwrap();
    seed[p as usize]
}

fn source(q: u64) -> u64 {
    let n = ((2 * q).isqrt()..).find(|n| n * (n + 1) / 2 > q).unwrap();
    2 * n - 2 - (q - n * (n - 1) / 2)
}

fn password(seed: &[u8], from: u64, len: usize) -> String {
    (from..from + len as u64)
        .map(|i| letter_at(seed, i) as char)
        .collect()
}

fn parse(input: &str) -> Params<'_> {
    let mut values = input.lines().map(|l| l.split_once(':').unwrap().1.trim());
    let seed = values.next().unwrap();
    let start = values.next().unwrap().parse().unwrap();
    let length = values.next().unwrap().parse().unwrap();
    Params {
        seed: seed.as_bytes(),
        start,
        length,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const CASE_A: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_parse() {
        let p = parse(CASE_A);
        assert_eq!(p.seed, b"abcde");
        assert_eq!((p.start, p.length), (60, 8));
    }

    #[test]
    fn test_part_one() {
        assert_eq!(Day8.part_one(CASE_A), "dceacbed".to_string().into());
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day8.part_two(CASE_A), "edebcaac".to_string().into());
    }
}
