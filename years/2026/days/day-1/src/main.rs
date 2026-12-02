use std::collections::HashMap;

use common::*;

include_input!(INPUT);

fn parse_values(input: &str) -> anyhow::Result<HashMap<u16, usize>> {
    println!("{}", input);
    let values = input.lines().map(str::parse::<u16>);
    let mut output = HashMap::new();

    for value in values {
        *output.entry(value?).or_default() += 1;
    }

    Ok(output)
}

fn part_one(table: &HashMap<u16, usize>) -> u32 {
    let mut values = table.iter().collect::<Vec<_>>();

    values.sort_by_key(|(_, count)| *count);

    let values = values.iter().rev().take(3).map(|(id, _)| **id as u32);

    values.product()
}

fn part_two(table: &HashMap<u16, usize>) -> u32 {
    let mut values = table.iter().collect::<Vec<_>>();

    values.sort_by_key(|(_, count)| *count);

    let values = values.iter().take(3).map(|(id, _)| **id as u32);

    values.product()
}

fn main() -> anyhow::Result<()> {
    let table = parse_values(INPUT)?;

    advent_solution(2026, 1, part_one(&table), part_two(&table));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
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
76";

    #[test]
    fn part_one_example() {
        let table = parse_values(EXAMPLE).unwrap();

        assert_eq!(part_one(&table), 186276);
    }

    #[test]
    fn part_two_example() {
        let table = parse_values(EXAMPLE).unwrap();

        assert_eq!(part_two(&table), 193050)
    }
}
