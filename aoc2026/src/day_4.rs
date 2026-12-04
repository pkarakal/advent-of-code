use common::{Answer, Solution};
use itertools::Itertools;

#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

pub struct Day4;

impl Solution for Day4 {
    fn name(&self) -> String {
        "Day 4".into()
    }
    fn part_one(&self, input: &str) -> Answer {
        parse(input)
            .iter()
            .map(|line| minimize(line))
            .sum::<u64>()
            .into()
    }

    fn part_two(&self, input: &str) -> Answer {
        let line = parse(input).concat();
        minimize(&line).into()
    }
}

fn minimize(line: &[Color]) -> u64 {
    (1..=line.len()).find(|&p| fits(line, p)).unwrap_or(0) as u64
}

fn fits(line: &[Color], p: usize) -> bool {
    // let mut colors = vec![Color::Any; p];
    //
    // for (i, &color) in line.iter().enumerate() {
    //     let slot = &mut colors[i % p];
    //     match (color, *slot) {
    //         (Color::Any, _) => (),
    //         (c, Color::Any) => *slot = c,
    //         (c, s) if c == s => (),
    //         _ => return false
    //     }
    // }
    // return true
    (0..p).all(|k| {
        line[k..]
            .iter()
            .step_by(p)
            .filter(|&&c| c != Color::Any)
            .all_equal()
    })
}

fn parse(input: &str) -> Vec<Vec<Color>> {
    input
        .lines()
        .map(|line| line.chars().map(map_color).collect())
        .collect()
}

fn map_color(c: char) -> Color {
    match c {
        'r' => Color::Red,
        'o' => Color::Orange,
        'y' => Color::Yellow,
        'g' => Color::Green,
        'b' => Color::Blue,
        'v' => Color::Violet,
        '?' => Color::Any,
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod test {
    use crate::day_4::Day4;
    use common::Solution;

    const CASE_A: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const CASE_B: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_part_one() {
        assert_eq!(Day4.part_one(CASE_A), 16u64.into())
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day4.part_two(CASE_B), 16u64.into())
    }
}
