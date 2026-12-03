use std::cmp::min;

use crate::util::grid::Grid;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input).unwrap()
}

pub fn part1(map: &Grid<u8>) -> u32 {
    let mut squares = 0;

    for x in 0..(map.width() - 1) {
        for y in 0..(map.height() - 1) {
            if map[(x, y)] != b'#' {
                continue;
            }

            let dist_to_right = map.width() - 1 - x;
            let dist_to_bottom = map.height() - 1 - y;

            // The maximum side length of the square
            let max_size = min(dist_to_right, dist_to_bottom);

            for size in 1..=max_size {
                if map[(x + size, y)] == b'#'
                    && map[(x, y + size)] == b'#'
                    && map[(x + size, y + size)] == b'#'
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

pub fn part2(map: &Grid<u8>) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let test_cases = [
            (
                "#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....
",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....
",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#
",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#
",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#
",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.
",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#
",
                5,
            ),
            (
                "#####
#####
#####
#####
#####
",
                30,
            ),
        ];

        for (input, num_squares) in test_cases {
            assert_eq!(part1(&parse(input)), num_squares)
        }
    }
}
