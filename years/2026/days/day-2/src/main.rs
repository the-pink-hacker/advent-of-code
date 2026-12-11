use advent_2026::Color6;
use std::collections::HashMap;

use advent::prelude::*;

include_input!(INPUT);

trait Waypoint {
    fn distance(self, next: Self) -> u8;
}

impl Waypoint for Color6 {
    fn distance(self, next: Self) -> u8 {
        if next > self {
            next as u8 - self as u8
        } else {
            6 + next as u8 - self as u8
        }
    }
}

fn get_waypoints(input: &str) -> impl Iterator<Item = anyhow::Result<Color6>> {
    input
        .bytes()
        // Ignore new line etc
        .filter(|char| !char.is_ascii_whitespace())
        .map(Color6::try_from)
}

fn part_one(program: &str) -> anyhow::Result<u32> {
    let mut current = Color6::default();
    let mut total = 0;

    for waypoint in get_waypoints(program) {
        let next = waypoint?;
        total += u32::from(current.distance(next));
        current = next;
    }

    Ok(total)
}

fn part_two(program: &str) -> anyhow::Result<u32> {
    let mut table = HashMap::<_, u32>::new();

    for waypoint in get_waypoints(program) {
        let waypoint = waypoint?;
        *table.entry(waypoint).or_default() += 1;
    }

    let search = [
        Color6::Red,
        Color6::Violet,
        Color6::Blue,
        Color6::Green,
        Color6::Yellow,
        Color6::Orange,
    ]
    .into_iter();

    let mut current = Color6::default();
    let mut total = 0;

    for next in search {
        if let Some(next_count) = table.get(&next) {
            total += u32::from(current.distance(next));
            current = next;

            if *next_count > 1 {
                total += 6 * (next_count - 1);
            }
        }
    }

    Ok(total)
}

fn main() -> anyhow::Result<()> {
    advent_solution(2026, 1, part_one(INPUT)?, part_two(INPUT)?);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one_0() {
        assert_eq!(part_one("obbvb").unwrap(), 16);
    }

    #[test]
    fn example_part_one_1() {
        assert_eq!(part_one("roygbv").unwrap(), 11);
    }

    #[test]
    fn example_part_one_2() {
        assert_eq!(part_one("vbgyor").unwrap(), 30);
    }

    #[test]
    fn example_part_one_3() {
        assert_eq!(part_one("vvvvvv").unwrap(), 35);
    }

    #[test]
    #[cfg(feature = "final")]
    fn example_part_one_final() {
        assert_eq!(part_one(INPUT).unwrap(), 3_790);
    }

    #[test]
    fn example_part_two_0() {
        assert_eq!(part_two("rybryb").unwrap(), 32);
    }

    #[test]
    fn example_part_two_1() {
        assert_eq!(part_two("vrvbvg").unwrap(), 33);
    }

    #[test]
    fn example_part_two_2() {
        assert_eq!(part_two("groovyyoyo").unwrap(), 55);
    }

    #[test]
    fn example_part_two_3() {
        assert_eq!(part_two("roygbvroygbvroygbv").unwrap(), 103);
    }

    #[test]
    #[cfg(feature = "final")]
    fn example_part_two_final() {
        assert_eq!(part_two(INPUT).unwrap(), 6_409);
    }
}
