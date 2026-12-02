use std::{collections::HashMap, println};

#[allow(dead_code)]
pub fn main() {
    let input = include_str!("input.txt");

    println!("PART 1: {}", part1(input));
    println!("PART 2: {}", part2(input));
}

fn part1(input: &str) -> i32 {
    let mut distance: i32 = 0;

    for next_waypoint in input.chars() {
        let Some(offset) = waypoint_offset(next_waypoint) else {
            break;
        };

        distance += forward_steps(distance % WAYPOINT_COUNT, offset);
    }

    distance
}

fn part2(input: &str) -> i32 {
    let counts: HashMap<char, i32> = input.chars().fold(HashMap::new(), |mut acc, waypoint| {
        *acc.entry(waypoint).or_default() += 1;
        acc
    });

    let mut distance: i32 = 0;
    let mut current_offset = 0;

    for next_waypoint in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let Some(&count) = counts.get(&next_waypoint) else {
            continue;
        };

        let Some(next_waypoint_offset) = waypoint_offset(next_waypoint) else {
            continue;
        };

        distance +=
            forward_steps(current_offset, next_waypoint_offset) + WAYPOINT_COUNT * (count - 1);
        current_offset = next_waypoint_offset;
    }

    distance
}

const WAYPOINT_COUNT: i32 = 6;

fn waypoint_offset(waypoint: char) -> Option<i32> {
    match waypoint {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn forward_steps(from: i32, to: i32) -> i32 {
    let delta = (to - from).rem_euclid(WAYPOINT_COUNT);
    if delta == 0 { WAYPOINT_COUNT } else { delta }
}
