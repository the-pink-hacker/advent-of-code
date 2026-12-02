use common::*;

include_input!(INPUT);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn distance(&self, next: Self) -> u8 {
        if next > *self {
            next as u8 - *self as u8
        } else {
            6 + next as u8 - *self as u8
        }
    }
}

impl TryFrom<u8> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> anyhow::Result<Self> {
        match value {
            b'r' => Ok(Self::Red),
            b'o' => Ok(Self::Orange),
            b'y' => Ok(Self::Yellow),
            b'g' => Ok(Self::Green),
            b'b' => Ok(Self::Blue),
            b'v' => Ok(Self::Violet),
            _ => Err(anyhow::anyhow!("Unknown waypoint color of 0b{value}")),
        }
    }
}

fn get_waypoints(input: &str) -> impl Iterator<Item = anyhow::Result<Waypoint>> {
    input
        .bytes()
        // Ignore new line etc
        .filter(|char| !char.is_ascii_whitespace())
        .map(Waypoint::try_from)
}

fn part_one(program: &str) -> anyhow::Result<u32> {
    let mut current = Waypoint::Red;
    let mut total = 0;

    for waypoint in get_waypoints(program) {
        let next = waypoint?;
        total += current.distance(next) as u32;
        current = next;
    }

    Ok(total)
}

fn main() -> anyhow::Result<()> {
    advent_solution(2026, 1, part_one(INPUT)?, 0);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one_0() {
        assert_eq!(part_one("roygbv").unwrap(), 11);
    }

    #[test]
    fn example_part_one_1() {
        assert_eq!(part_one("vbgyor").unwrap(), 30);
    }

    #[test]
    fn example_part_one_2() {
        assert_eq!(part_one("vvvvvv").unwrap(), 35);
    }
}
