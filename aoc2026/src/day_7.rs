use common::{Answer, Solution};
use std::collections::{HashMap, HashSet};

const EPS: f64 = 1e-9;

pub struct Day7;

impl Solution for Day7 {
    fn name(&self) -> String {
        "Day 7".into()
    }

    fn part_one(&self, input: &str) -> Answer {
        locate(input, "SHOVEL").into()
    }

    fn part_two(&self, input: &str) -> Answer {
        locate(input, "X").into()
    }
}

struct Equation<'a> {
    terms: Vec<(f64, &'a str)>,
    rhs: (f64, f64),
}

fn parse(input: &str) -> Vec<Equation<'_>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                [s, "is", "at", p] => Equation {
                    terms: vec![(1.0, *s)],
                    rhs: pair(p),
                },
                [s, "is", v, "from", o] => Equation {
                    terms: vec![(1.0, *s), (-1.0, *o)],
                    rhs: pair(v),
                },
                [s, "is", "between", a, "and", b] => Equation {
                    terms: vec![(2.0, *s), (-1.0, *a), (-1.0, *b)],
                    rhs: (0.0, 0.0),
                },
                _ => panic!("unrecognised line: {line}"),
            }
        })
        .collect()
}

fn pair(s: &str) -> (f64, f64) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("expected `x,y`, got {s:?}"));
    (x.parse().unwrap(), y.parse().unwrap())
}

fn locate(input: &str, target: &str) -> (i64, i64) {
    let equations = parse(input);

    let col: HashMap<&str, usize> = equations
        .iter()
        .flat_map(|eq| eq.terms.iter().map(|&(_, name)| name))
        .collect::<HashSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();
    let n = col.len();

    let mut mat: Vec<Vec<f64>> = equations
        .iter()
        .map(|eq| {
            let mut row = vec![0.0; n + 2];
            for &(c, name) in &eq.terms {
                row[col[name]] += c;
            }
            row[n] = eq.rhs.0;
            row[n + 1] = eq.rhs.1;
            row
        })
        .collect();

    reduce(&mut mat, n);

    let t = *col
        .get(target)
        .unwrap_or_else(|| panic!("{target} never mentioned"));
    let row = mat
        .iter()
        .find(|row| row[t].abs() > EPS && (0..n).all(|c| c == t || row[c].abs() < EPS))
        .unwrap_or_else(|| panic!("{target} is not uniquely determined"));

    let (x, y) = (row[n] / row[t], row[n + 1] / row[t]);
    assert!(
        (x - x.round()).abs() < 1e-6 && (y - y.round()).abs() < 1e-6,
        "non-integer answer: ({x}, {y})"
    );
    (x.round() as i64, y.round() as i64)
}

fn reduce(mat: &mut [Vec<f64>], n: usize) {
    let mut r = 0;
    for c in 0..n {
        let Some(p) = (r..mat.len()).max_by(|&a, &b| mat[a][c].abs().total_cmp(&mat[b][c].abs()))
        else {
            break;
        };
        if mat[p][c].abs() < EPS {
            continue;
        }
        mat.swap(r, p);
        let piv = mat[r][c];
        mat[r].iter_mut().for_each(|v| *v /= piv);
        let pivot_row = mat[r].clone();
        mat.iter_mut()
            .enumerate()
            .filter(|(i, row)| *i != r && row[c].abs() > EPS)
            .for_each(|(_, row)| {
                let f = row[c];
                row.iter_mut()
                    .zip(&pivot_row)
                    .for_each(|(v, p)| *v -= f * p);
            });
        r += 1;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const CASE_A: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part_one() {
        assert_eq!(Day7.part_one(CASE_A), (10185, 13797).into());
    }

    #[test]
    fn test_linked_lines() {
        let input = "P is at 10,10\nP is between Q and R\nQ is +2,+2 from R\n";
        assert_eq!(locate(input, "Q"), (11, 11));
        assert_eq!(locate(input, "R"), (9, 9));
    }
}
