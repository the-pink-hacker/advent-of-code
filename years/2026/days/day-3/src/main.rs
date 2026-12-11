use std::collections::HashSet;

use advent::prelude::*;
use anyhow::bail;

include_input!(INPUT);

#[derive(Debug)]
struct Grid {
    trees: HashSet<(usize, usize)>,
    width: usize,
    height: usize,
}

impl Grid {
    fn from_str(value: &str) -> anyhow::Result<Self> {
        let mut lines = value.lines();
        let (width, height) = if let Some(first) = lines.next() {
            (first.len(), lines.count() + 1)
        } else {
            bail!("No new lines found.")
        };
        let trees = advent::width_height_2d_iter(width, height)
            .zip(value.bytes().filter(|x| !x.is_ascii_whitespace()))
            .filter_map(|(position, x)| if x == b'#' { Some(position) } else { None })
            .collect();

        Ok(Self::new(trees, width, height))
    }

    fn new(trees: HashSet<(usize, usize)>, width: usize, height: usize) -> Self {
        Self {
            trees,
            width,
            height,
        }
    }

    fn calculate_courners(&self) -> u32 {
        let mut count = 0;

        for (x, y) in self.trees.iter().copied() {
            // Skip trees on the right or bottom edge
            if x == self.width - 1 || y == self.height - 1 {
                continue;
            }

            let max_width = self.width - x;
            let max_height = self.height - y;
            // The max size the square could be
            let max_size = max_width.min(max_height);

            for offset in 1..max_size {
                let offset_x = x + offset;
                let offset_y = y + offset;

                // Top right courner of square
                if self.trees.contains(&(offset_x, y))
                    // Bottom left
                    && self.trees.contains(&(x, offset_y))
                    // Bottom right
                    && self.trees.contains(&(offset_x, offset_y))
                {
                    count += 1;
                }
            }
        }

        count
    }

    fn calculate_courners_rotated(&self) -> u32 {
        let mut count = 0;

        for (x, y) in self.trees.iter().copied() {
            // Skip trees on the right or bottom edge
            if x == self.width - 1 || y == self.height - 1 {
                continue;
            }

            let max_width = self.width - x;
            let max_height = self.height - y;
            // The max size the square could be
            let max_size = max_width.max(max_height);

            for offset in 1..max_size {
                let offset_x = x + offset;
                let offset_y = y + offset;

                for i in 0..offset {
                    // Top right courner of square
                    if self.trees.contains(&(offset_x.wrapping_sub(i), y.wrapping_add(i)))
                    // Bottom left
                    && self.trees.contains(&(x.wrapping_sub(i), offset_y.wrapping_sub(i)))
                    // Bottom right
                    && self.trees.contains(&(offset_x.wrapping_sub(i * 2), offset_y))
                    {
                        count += 1;
                    }
                }
            }
        }

        count
    }
}

fn main() -> anyhow::Result<()> {
    let grid = Grid::from_str(INPUT)?;

    advent_solution(
        2026,
        3,
        grid.calculate_courners(),
        grid.calculate_courners_rotated(),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example_1_0() {
        let input = "#...#
.....
.....
.....
#...#
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 1);
    }

    #[test]
    fn part_one_example_1_1() {
        let input = ".#..#
.....
.....
.#..#
.....
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 1);
    }

    #[test]
    fn part_one_example_1_2() {
        let input = ".....
.....
.##..
.##..
.....
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 1);
    }

    #[test]
    fn part_one_example_1_3() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 1);
    }

    #[test]
    fn part_one_example_2_0() {
        let input = "#..#
.##.
.##.
#..#
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 2);
    }

    #[test]
    fn part_one_example_2_1() {
        let input = "#...#
.....
..#.#
.....
#.#.#
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 2);
    }

    #[test]
    fn part_one_example_2_2() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 2);
    }

    #[test]
    fn part_one_example_2_3() {
        let input = ".##..
.##.#
.....
#.##.
..##.
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 2);
    }

    #[test]
    fn part_one_example_5() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 5);
    }

    #[test]
    fn part_one_example_30() {
        let input = "#####
#####
#####
#####
#####
";
        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners(), 30);
    }

    #[test]
    #[cfg(feature = "final")]
    fn part_one_final() {
        let grid = Grid::from_str(INPUT).unwrap();
        assert_eq!(grid.calculate_courners(), 314);
    }

    #[test]
    fn part_two_example_1_0() {
        let input = "#...#
.....
.....
.....
#...#
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 1);
    }

    #[test]
    fn part_two_example_1_1() {
        let input = ".#...
....#
.....
#....
...#.
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 1);
    }

    #[test]
    fn part_two_example_1_2() {
        let input = "..#..
.....
#...#
.....
..#..
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 1);
    }

    #[test]
    fn part_two_example_1_3() {
        let input = "....#..
.......
#......
.......
......#
.......
..#....
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 1);
    }

    #[test]
    fn part_two_example_6_0() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 6);
    }

    #[test]
    fn part_two_example_6_1() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 6);
    }

    #[test]
    fn part_two_example_5() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 5);
    }

    #[test]
    fn part_two_example_196() {
        let input = "#######
#######
#######
#######
#######
#######
#######
";

        let grid = Grid::from_str(input).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 196);
    }

    #[test]
    #[cfg(feature = "final")]
    fn part_two_final() {
        let grid = Grid::from_str(INPUT).unwrap();
        assert_eq!(grid.calculate_courners_rotated(), 1596);
    }
}
