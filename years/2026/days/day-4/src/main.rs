#![feature(iterator_try_collect)]

use advent::prelude::*;
use advent_2026::Color6;

include_input!(INPUT);

fn parse_barcode(input: &str) -> anyhow::Result<Vec<Color6>> {
    input.bytes().map(Color6::try_from).try_collect()
}

fn count_instructions(barcode: &[Color6]) -> usize {
    let max_length = barcode.len();

    'chunk: for length in 1..max_length {
        let mut search = vec![Color6::Unknown; length];

        for chunk in barcode.chunks(length) {
            for (i, color) in chunk
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, color)| !color.is_unknown())
            {
                let current = &mut search[i];

                if current.is_unknown() {
                    *current = color;
                } else if *current != color {
                    continue 'chunk;
                }
            }
        }
        return length;
    }

    max_length
}

fn part_one(input: &str) -> anyhow::Result<usize> {
    input
        .lines()
        .map(parse_barcode)
        .map(|barcode| barcode.map(|barcode| count_instructions(&barcode)))
        .sum()
}

fn part_two(input: &str) -> anyhow::Result<usize> {
    input
        .bytes()
        .filter(|x| !x.is_ascii_whitespace())
        .map(Color6::try_from)
        .try_collect::<Vec<_>>()
        .map(|barcode| count_instructions(&barcode))
}

fn main() -> anyhow::Result<()> {
    advent_solution(2026, 4, part_one(INPUT)?, part_two(INPUT)?);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let barcodes = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        let mut barcodes_iter = barcodes
            .lines()
            .map(parse_barcode)
            .map(|barcode| count_instructions(&barcode.unwrap()));

        assert_eq!(barcodes_iter.next(), Some(3));
        assert_eq!(barcodes_iter.next(), Some(2));
        assert_eq!(barcodes_iter.next(), Some(5));
        assert_eq!(barcodes_iter.next(), Some(4));
        assert_eq!(barcodes_iter.next(), Some(1));
        assert_eq!(barcodes_iter.next(), Some(1));
        assert_eq!(barcodes_iter.next(), None);

        assert_eq!(part_one(barcodes).unwrap(), 16);
    }

    #[test]
    #[cfg(feature = "final")]
    fn part_one_final() {
        assert_eq!(part_one(INPUT).unwrap(), 7897);
    }

    #[test]
    fn part_two_example() {
        let barcode =
            parse_barcode("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r")
                .unwrap();
        assert_eq!(count_instructions(&barcode), 16);
    }

    #[test]
    #[cfg(feature = "final")]
    fn part_two_final() {
        assert_eq!(part_two(INPUT).unwrap(), 1589);
    }
}
