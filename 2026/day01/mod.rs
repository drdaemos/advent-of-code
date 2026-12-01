use std::collections::HashMap;

use advent_of_code::utils::get_file_contents;
use itertools::Itertools;

pub fn day01() {
    let input = get_file_contents("2026/day01/input.txt");
    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

fn part_one(input: &str) -> isize {
    let ids = parse_id_map(&input);
    return multiply_vec(get_top_n(ids, 3, false));
}

fn part_two(input: &str) -> isize {
    let ids = parse_id_map(&input);
    return multiply_vec(get_top_n(ids, 3, true));
}

// key-ordered map of (id, frequency)
fn parse_id_map(input: &str) -> HashMap<isize, isize> {
    return input
        .trim()
        .split("\n")
        .fold(HashMap::new(), |mut ids, line| {
            *ids.entry(to_isize(line)).or_insert(0) += 1;
            ids
        });
}

fn get_top_n(ids: HashMap<isize, isize>, n: usize, asc: bool) -> Vec<isize> {
    return ids
        .into_iter()
        .sorted_by(|a, b| {
            if asc {
                Ord::cmp(&a.1, &b.1)
            } else {
                Ord::cmp(&b.1, &a.1)
            }
        })
        .map(|entry: (isize, isize)| entry.0)
        .take(n)
        .collect_vec();
}

fn to_isize(input: &str) -> isize {
    return input.parse().unwrap();
}

fn multiply_vec(vec: Vec<isize>) -> isize {
    return vec.into_iter().reduce(|acc, i| acc * i).unwrap();
}

#[cfg(test)]
mod tests {
    use crate::day01::part_one;
    use crate::day01::part_two;

    const INPUT: &str = "
57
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
    fn part_one_test() {
        let result = part_one(INPUT);
        assert_eq!(result, 186276);
    }

    #[test]
    fn part_two_test() {
        let result = part_two(INPUT);
        assert_eq!(result, 193050);
    }
}
