use std::collections::HashMap;

#[allow(dead_code)]
pub fn main() {
    let input = include_str!("input.txt");

    println!("PART 1: {}", part1(input));
    println!("PART 2: {}", part2(input));
}

fn part1(input: &str) -> u32 {
    parse_input(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> u32 {
    parse_input(input).iter().take(3).product()
}

fn parse_input(input: &str) -> Vec<u32> {
    let occurances_by_id: HashMap<u32, usize> = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id).or_default() += 1;
            acc
        });

    let mut sorted_occurances = occurances_by_id.into_iter().collect::<Vec<(u32, usize)>>();
    sorted_occurances.sort_by_key(|id| id.1);
    sorted_occurances.into_iter().map(|id| id.0).collect()
}
