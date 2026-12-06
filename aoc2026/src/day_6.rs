use common::{Answer, Solution};
use std::collections::{HashMap, HashSet, VecDeque};

type Point = (i64, i64);

fn orient(k: usize, (x, y): Point) -> Point {
    match k {
        0 => (x, y),
        1 => (-y, x),  // rotate 90 degrees
        2 => (-x, -y), // rotate 180 degrees
        3 => (y, -x),  // rotate 270 degrees
        4 => (y, x),   // swap x and y
        5 => (-x, y),  // mirror left-right
        6 => (-y, -x), // swap and negate both
        7 => (x, -y),  // mirror top-bottom
        _ => unreachable!(),
    }
}

fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

pub struct Day6;

impl Solution for Day6 {
    fn name(&self) -> String {
        "Day 6".into()
    }

    fn part_one(&self, input: &str) -> Answer {
        find_center(&parse(input)).into()
    }

    fn part_two(&self, input: &str) -> Answer {
        place(&parse(input), [(47, 30), (29, 59), (56, 35)], 2026).into()
    }
}

fn boundary(graph: &HashMap<u64, HashSet<u64>>) -> Vec<u64> {
    graph
        .iter()
        .filter(|(_, b)| b.len() < 4)
        .map(|(&a, _)| a)
        .collect()
}

fn distances_from(graph: &HashMap<u64, HashSet<u64>>, starts: &[u64]) -> HashMap<u64, usize> {
    let mut queue = VecDeque::new();
    let mut dist = HashMap::new();

    for &light in starts {
        dist.insert(light, 0);
        queue.push_back(light);
    }

    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &neighbor in &graph[&light] {
            if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(neighbor) {
                e.insert(d + 1);
                queue.push_back(neighbor);
            }
        }
    }

    dist
}

fn find_center(graph: &HashMap<u64, HashSet<u64>>) -> u64 {
    distances_from(graph, &boundary(graph))
        .into_iter()
        .max_by_key(|&(_, d)| d)
        .unwrap()
        .0
}

fn layout(graph: &HashMap<u64, HashSet<u64>>) -> HashMap<u64, (i64, i64)> {
    let n = (graph.len() as f64).sqrt().round() as i64;

    let corners = graph
        .iter()
        .filter(|(_, b)| b.len() == 2)
        .map(|(&a, _)| a)
        .collect::<Vec<_>>();

    let c0 = corners[0];
    let d0 = distances_from(graph, &[c0]);

    let c1 = *corners.iter().find(|&&c| d0[&c] as i64 == n - 1).unwrap();
    let d1 = distances_from(graph, &[c1]);

    graph
        .keys()
        .map(|&light| {
            let a = d0[&light] as i64;
            let b = d1[&light] as i64;
            let r = (a + b - (n - 1)) / 2;
            let c = (a - b + (n - 1)) / 2;
            (light, (r, c))
        })
        .collect()
}

fn place(graph: &HashMap<u64, HashSet<u64>>, targets: [Point; 3], id: u64) -> Point {
    let pos = layout(graph);

    let sheet = |light: u64| {
        let (r, c) = pos[&light];
        (c, r)
    };

    let v2 = sub(sheet(2), sheet(1));
    let v3 = sub(sheet(3), sheet(1));

    let w2 = sub(targets[1], targets[0]);
    let w3 = sub(targets[2], targets[0]);

    let k: usize = (0..8)
        .find(|&k| orient(k, v2) == w2 && orient(k, v3) == w3)
        .unwrap();

    let shift: Point = sub(targets[0], orient(k, sheet(1)));

    // turn, then slide
    let (x, y) = orient(k, sheet(id));
    (x + shift.0, y + shift.1)
}

fn parse(input: &str) -> HashMap<u64, HashSet<u64>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .flat_map(|line| {
            let (a, rest) = line.split_once('-').unwrap();
            let a: u64 = a.parse().unwrap();
            rest.split(',').map(move |s| (a, s.parse::<u64>().unwrap()))
        })
        .fold(HashMap::new(), |mut graph, (a, b)| {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
            graph
        })
}

#[cfg(test)]
mod test {
    use crate::day_6::{boundary, distances_from, find_center, layout, parse, place, Day6};
    use common::Solution;
    use std::collections::{HashMap, HashSet};

    const CASE_A: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_parse() {
        assert_eq!(parse(CASE_A).get(&6).unwrap().contains(&8), true);
        assert_eq!(parse(CASE_A).get(&5).unwrap().contains(&7), true);
        assert_eq!(parse(CASE_A).get(&5).unwrap().contains(&6), true);
        assert_eq!(parse(CASE_A).get(&5).unwrap().contains(&2), true);
    }

    #[test]
    fn test_boundary() {
        let graph = parse(CASE_A);
        let mut b = boundary(&graph);
        b.sort();
        assert_eq!(b, vec![1, 2, 3, 4, 5, 7, 8, 9]);
    }

    #[test]
    fn test_distances_from_corner() {
        let dist = distances_from(&parse(CASE_A), &[4]);
        assert_eq!(dist[&4], 0);
        assert_eq!(dist[&1], 1);
        assert_eq!(dist[&6], 2);
        assert_eq!(dist[&8], 3);
        assert_eq!(dist[&7], 4);
    }

    #[test]
    fn test_center() {
        assert_eq!(find_center(&parse(CASE_A)), 6);
    }

    #[test]
    fn test_layout() {
        let graph = parse(CASE_A);
        let pos = layout(&graph);

        // every light inside the 3x3 square
        for &(r, c) in pos.values() {
            assert!((0..3).contains(&r) && (0..3).contains(&c));
        }

        // no two lights in the same spot
        let distinct: HashSet<_> = pos.values().collect();
        assert_eq!(distinct.len(), 9);

        // connected lights are one step apart
        for (a, neighbors) in &graph {
            for b in neighbors {
                let (ra, ca) = pos[a];
                let (rb, cb) = pos[b];
                assert_eq!((ra - rb).abs() + (ca - cb).abs(), 1);
            }
        }
    }

    #[test]
    fn test_place() {
        let graph = parse(CASE_A);
        let targets = [(11, 20), (10, 22), (12, 20)];
        assert_eq!(place(&graph, targets, 7), (12, 22));
    }

    #[test]
    fn test_part_one() {
        assert_eq!(Day6.part_one(CASE_A), 6u64.into())
    }
}
