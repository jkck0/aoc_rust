pub fn parse(input: &str) -> &str {
    input.strip_suffix("\n").unwrap()
}

fn colour_val(colour: char) -> i32 {
    match colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn colour_char(colour_val: i32) -> char {
    match colour_val {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => unreachable!(),
    }
}

fn program_distance(program: impl Iterator<Item = char>) -> i32 {
    let mut pos = 0;

    for colour in program {
        let cur_col_val = pos % 6;
        let next_col_val = colour_val(colour);

        if next_col_val == cur_col_val {
            pos += 6;
        } else {
            pos += (next_col_val - cur_col_val).rem_euclid(6);
        }
    }

    pos
}

pub fn part1(program: &str) -> i32 {
    program_distance(program.chars())
}

struct RearrangedProgram {
    counts: [u32; 6],
    cur_colour: i32,
    finished: bool,
}

impl RearrangedProgram {
    pub fn new(counts: [u32; 6], start_colour: char) -> Self {
        Self {
            counts,
            cur_colour: colour_val(start_colour),
            finished: false,
        }
    }

    // The best next colour to pick is furthest away available colour,
    // which can be found by going backwards.
    fn choose_next_colour(&self) -> Option<i32> {
        for i in 1..6 {
            let new_colour = (self.cur_colour - i).rem_euclid(6);
            if self.counts[new_colour as usize] > 0 {
                return Some(new_colour);
            }
        }

        None
    }
}

impl Iterator for RearrangedProgram {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        // If there's more of the current colour left,
        // it's always the optimal choice to use that.
        // Otherwise, we need to pick a new colour.
        if self.counts[self.cur_colour as usize] == 0 {
            let Some(new_colour) = self.choose_next_colour() else {
                self.finished = true;
                return None;
            };
            self.cur_colour = new_colour;
        }

        self.counts[self.cur_colour as usize] -= 1;
        Some(colour_char(self.cur_colour))
    }
}

pub fn part2(program: &str) -> i32 {
    let mut colour_counts = [0; 6];
    for colour in program.chars() {
        colour_counts[colour_val(colour) as usize] += 1;
    }

    program_distance(RearrangedProgram::new(colour_counts, 'r'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let test_cases = [
            ("roygbv", 11),
            ("obbvb", 16),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (program, pos) in test_cases {
            assert_eq!(part1(program), pos);
        }
    }

    #[test]
    fn test_part2() {
        let test_cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (program, pos) in test_cases {
            assert_eq!(part2(program), pos);
        }
    }
}
