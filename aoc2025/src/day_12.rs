use common::{Answer, Solution};
use itertools::Itertools;

type Cell = (i32, i32);

struct Region {
    w: usize,
    h: usize,
    counts: Vec<usize>,
}

struct Piece {
    rows: Vec<u64>,   // one mask per row; bit c = column c
    w: usize,         // width in columns
    first_col: usize, // column of the row-major first cell (always in row 0)
}

pub struct Day12;

impl Solution for Day12 {
    fn name(&self) -> String {
        "Day 12".into()
    }

    fn part_one(&self, input: &str) -> Answer {
        let (shapes, regions) = parse(input);
        let areas: Vec<usize> = shapes.iter().map(|s| s.len()).collect();
        let orients: Vec<Vec<Piece>> = shapes
            .iter()
            .map(|s| orientations(s).iter().map(|o| to_piece(o)).collect())
            .collect();
        (regions.iter().filter(|r| fits(r, &orients, &areas)).count() as u64).into()
    }

    fn part_two(&self, _input: &str) -> Answer {
        0u64.into()
    }
}

fn parse(input: &str) -> (Vec<Vec<Cell>>, Vec<Region>) {
    let mut blocks = input.trim().split("\n\n").collect_vec();
    let regions_block = blocks.pop().unwrap();

    let shapes = blocks
        .iter()
        .map(|block| {
            block
                .lines()
                .skip(1)
                .enumerate()
                .flat_map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .filter(|(_, c)| *c == '#')
                        .map(move |(x, _)| (y as i32, x as i32)) // (row, col)
                })
                .collect()
        })
        .collect();

    let regions = regions_block
        .lines()
        .map(|l| {
            let (dims, counts) = l.split_once(": ").unwrap();
            let (w, h) = dims.split_once('x').unwrap();
            Region {
                w: w.parse().unwrap(),
                h: h.parse().unwrap(),
                counts: counts.split(' ').map(|n| n.parse().unwrap()).collect(),
            }
        })
        .collect();

    (shapes, regions)
}

fn rotate(cells: &[Cell]) -> Vec<Cell> {
    cells.iter().map(|&(r, c)| (c, -r)).collect()
}

fn flip(cells: &[Cell]) -> Vec<Cell> {
    cells.iter().map(|&(r, c)| (r, -c)).collect()
}

fn normalize(mut cells: Vec<Cell>) -> Vec<Cell> {
    let min_r = cells.iter().map(|&(r, _)| r).min().unwrap();
    let min_c = cells.iter().map(|&(_, c)| c).min().unwrap();
    for (r, c) in cells.iter_mut() {
        *r -= min_r;
        *c -= min_c;
    }
    cells.sort_unstable();
    cells
}

fn orientations(shape: &[Cell]) -> Vec<Vec<Cell>> {
    std::iter::successors(Some(shape.to_vec()), |s| Some(rotate(s)))
        .take(4)
        .flat_map(|s| [flip(&s), s])
        .map(normalize)
        .unique()
        .collect()
}

fn to_piece(cells: &[Cell]) -> Piece {
    // cells are normalized and sorted, so cells[0] is the row-major first cell
    let h = cells.iter().map(|&(r, _)| r).max().unwrap() as usize + 1;
    let w = cells.iter().map(|&(_, c)| c).max().unwrap() as usize + 1;
    let mut rows = vec![0u64; h];
    for &(r, c) in cells {
        rows[r as usize] |= 1 << c;
    }
    Piece {
        rows,
        w,
        first_col: cells[0].1 as usize,
    }
}

fn can_place(grid: &[u64], grid_w: usize, p: &Piece, x: usize, y: usize) -> bool {
    x + p.w <= grid_w
        && y + p.rows.len() <= grid.len()
        && p.rows
            .iter()
            .enumerate()
            .all(|(i, &m)| grid[y + i] & (m << x) == 0)
}

fn toggle(grid: &mut [u64], p: &Piece, x: usize, y: usize) {
    for (i, &m) in p.rows.iter().enumerate() {
        grid[y + i] ^= m << x;
    }
}

/// Decide the first empty cell: either a piece's first cell lands on it,
/// or it stays empty and spends one unit of slack.
fn solve(
    grid: &mut [u64],
    w: usize,
    counts: &mut [usize],
    orients: &[Vec<Piece>],
    slack: usize,
    pos: usize,
) -> bool {
    if counts.iter().all(|&c| c == 0) {
        return true;
    }
    let Some(pos) = (pos..w * grid.len()).find(|&p| (grid[p / w] >> (p % w)) & 1 == 0) else {
        return false; // board full but pieces remain
    };
    let (y, x) = (pos / w, pos % w);

    for shape in 0..counts.len() {
        if counts[shape] == 0 {
            continue;
        }
        counts[shape] -= 1;
        for p in &orients[shape] {
            if x < p.first_col {
                continue;
            }
            let ox = x - p.first_col;
            if can_place(grid, w, p, ox, y) {
                toggle(grid, p, ox, y);
                if solve(grid, w, counts, orients, slack, pos + 1) {
                    return true;
                }
                toggle(grid, p, ox, y);
            }
        }
        counts[shape] += 1;
    }

    // leave this cell empty, if we can afford the waste
    if slack > 0 {
        grid[y] |= 1 << x;
        if solve(grid, w, counts, orients, slack - 1, pos + 1) {
            return true;
        }
        grid[y] ^= 1 << x;
    }
    false
}

fn fits(region: &Region, orients: &[Vec<Piece>], areas: &[usize]) -> bool {
    let total: usize = region.counts.iter().zip(areas).map(|(&n, &a)| n * a).sum();
    let cells = region.w * region.h;
    if total > cells {
        return false;
    }
    // Every shape fits in a 3x3 box, so if each present can get its own
    // box, it trivially fits.
    let n: usize = region.counts.iter().sum();
    if (region.w / 3) * (region.h / 3) >= n {
        return true;
    }
    let mut grid = vec![0u64; region.h];
    let mut counts = region.counts.clone();
    solve(&mut grid, region.w, &mut counts, orients, cells - total, 0)
}

#[cfg(test)]
mod test {
    use crate::day_12::Day12;
    use common::Solution;

    const CASE_A: &str = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2
";

    #[test]
    fn test_part_one() {
        assert_eq!(Day12.part_one(CASE_A), 2u64.into())
    }
}
