use common::{Answer, Solution};
use rayon::prelude::*;

#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug)]
enum Position {
    Tree,
    Ground,
}

pub struct Day3;

impl Solution for Day3 {
    fn name(&self) -> String {
        "Day 3".into()
    }
    fn part_one(&self, input: &str) -> Answer {
        let map = parse(input);
        count_squares(&map).into()
    }

    fn part_two(&self, input: &str) -> Answer {
        let map = parse(input);
        count_squares_rotated(&map).into()
    }
}

fn count_squares(grid: &[Vec<Position>]) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();

    let is_tree = |r: usize, c: usize| grid[r][c] == Position::Tree;

    grid.iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &p)| p == Position::Tree)
                .map(move |(col, _)| (row, col))
        })
        .map(|(row, col)| {
            let limit = (rows - row).min(cols - col);
            (1..limit)
                .filter(|&s| {
                    is_tree(row, col + s) && is_tree(row + s, col) && is_tree(row + s, col + s)
                })
                .count()
        })
        .sum()
}

fn count_squares_rotated(grid: &[Vec<Position>]) -> usize {
    let rows = grid.len() as i32;
    let cols = grid[0].len() as i32;
    let max = rows.max(cols);

    let is_tree = |r: i32, c: i32| {
        r >= 0 && c >= 0 && r < rows && c < cols && grid[r as usize][c as usize] == Position::Tree
    };

    let trees = grid
        .iter()
        .enumerate()
        .flat_map(|(r, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &p)| p == Position::Tree)
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect::<Vec<(i32, i32)>>();

    trees
        .par_iter()
        .map(|(r, c)| {
            (1..max)
                .flat_map(|dr| (0..max).map(move |dc| (dr, dc)))
                .filter(|&(dr, dc)| {
                    is_tree(r + dr, c + dc)
                        && is_tree(r - dc, c + dr)
                        && is_tree(r + dr - dc, c + dc + dr)
                })
                .count()
        })
        .sum()
}

fn parse(input: &str) -> Vec<Vec<Position>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Position::Tree,
                    '.' => Position::Ground,
                    _ => panic!("Invalid character: {}", c),
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod test {
    use crate::day_3::Day3;
    use common::Solution;

    const CASE_A: &str = "#...#
.....
.....
.....
#...#
";
    const CASE_B: &str = ".....
.....
.##..
.##..
.....
";
    const CASE_C: &str = "#..#
.##.
.##.
#..#
";
    const CASE_D: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
    const CASE_E: &str = "#.#.#
.....
#.#.#
.....
#.#.#
";
    const CASE_F: &str = "#####
#####
#####
#####
#####
";

    const CASE_G: &str = ".#...
....#
.....
#....
...#.
";

    const CASE_H: &str = "..#..
.....
#...#
.....
..#..
";

    const CASE_I: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    const CASE_J: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const CASE_K: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";

    const CASE_L: &str = "#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn test_part_one() {
        assert_eq!(Day3.part_one(CASE_A), 1usize.into());
        assert_eq!(Day3.part_one(CASE_B), 1usize.into());
        assert_eq!(Day3.part_one(CASE_C), 2usize.into());
        assert_eq!(Day3.part_one(CASE_D), 2usize.into());
        assert_eq!(Day3.part_one(CASE_E), 5usize.into());
        assert_eq!(Day3.part_one(CASE_F), 30usize.into());
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day3.part_two(CASE_G), 1usize.into());
        assert_eq!(Day3.part_two(CASE_H), 1usize.into());
        assert_eq!(Day3.part_two(CASE_I), 6usize.into());
        assert_eq!(Day3.part_two(CASE_J), 6usize.into());
        assert_eq!(Day3.part_two(CASE_K), 5usize.into());
        assert_eq!(Day3.part_two(CASE_L), 196usize.into());
    }
}
