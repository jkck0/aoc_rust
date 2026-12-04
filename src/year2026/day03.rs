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
    let mut squares = 0;

    for x in 0..(map.width() - 1) {
        for y in 0..(map.height() - 1) {
            if map[(x, y)] != b'#' {
                continue;
            }

            let dist_to_right = map.width() - 1 - x;
            let dist_to_bottom = map.height() - 1 - y;
            let dist_to_left = x;

            // The maximum side length of the square
            let max_size = min(dist_to_right, dist_to_bottom);

            // The x offset of the top right corner from the top left
            for x_offset in 1..=max_size {
                // The y offset of the top right corner from the top left
                // Each spot that the top right corner moves down, the
                // bottom left corner moves left and the bottom right
                // corner moves down. This places an upper bound on how
                // many y offsets we need to check.
                for y_offset in 0..=min(dist_to_left, dist_to_bottom - x_offset) {
                    if map[(x + x_offset, y + y_offset)] == b'#'
                        && map[(x + x_offset - y_offset, y + y_offset + x_offset)] == b'#'
                        && map[(x - y_offset, y + x_offset)] == b'#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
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

    #[test]
    fn test_part2() {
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
                ".#...
....#
.....
#....
...#.
",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..
",
                1,
            ),
            (
                "....#..
.......
#......
.......
......#
.......
..#....
",
                1,
            ),
            (
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
                6,
            ),
            (
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
                6,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#
",
                5,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######
",
                196,
            ),
        ];

        for (input, num_squares) in test_cases {
            assert_eq!(part2(&parse(input)), num_squares)
        }
    }
}
