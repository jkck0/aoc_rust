use std::collections::{HashSet, VecDeque};

#[derive(Debug, PartialEq, Eq)]
pub enum Button {
    Bksp,
    Oct,
    Add(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
}

pub fn parse(input: &str) -> Vec<Button> {
    input
        .split_ascii_whitespace()
        .map(|button| {
            let inner = button.strip_prefix("[").unwrap().strip_suffix("]").unwrap();

            use Button as B;
            let (first, rest) = inner.split_at(1);
            if first == "b" {
                B::Bksp
            } else if first == "o" {
                B::Oct
            } else if first == "*" {
                B::Mul(rest.parse().unwrap())
            } else if first == "/" {
                B::Div(rest.parse().unwrap())
            } else if rest == "" {
                B::Add(first.parse().unwrap())
            } else {
                B::Replace(first.parse().unwrap(), rest[2..].parse().unwrap())
            }
        })
        .collect()
}

fn apply_button(cur: u32, button: &Button) -> u32 {
    let after = match button {
        Button::Bksp => cur / 10,
        Button::Oct => convert_octal(cur),
        Button::Add(x) => cur * 10 + x,
        Button::Mul(x) => cur * x,
        Button::Div(x) => cur / x,
        Button::Replace(from, to) => replace(cur, *from, *to),
    };

    if num_digits(after) > 4 { cur } else { after }
}

fn convert_octal(mut n: u32) -> u32 {
    let mut octal = 0;
    let mut pos = 1;
    while n > 0 {
        octal += (n % 8) * pos;
        pos *= 10;
        n /= 8;
    }

    octal
}

fn replace(mut n: u32, from: u32, to: u32) -> u32 {
    if n == 0 && from == 0 {
        return to;
    }

    let mut replaced = 0;
    let mut pos = 1;

    while n > 0 {
        let mut digit = n % 10;
        if digit == from {
            digit = to;
        }

        replaced += digit * pos;
        pos *= 10;
        n /= 10;
    }

    replaced
}

fn num_digits(n: u32) -> u32 {
    if n == 0 { 1 } else { n.ilog10() + 1 }
}

pub fn part1(buttons: &[Button]) -> u32 {
    let mut states = VecDeque::from([(0, 0)]);
    let mut seen_nums = HashSet::new();

    while let Some((cur, step)) = states.pop_front() {
        if seen_nums.insert(cur) && step < 3 {
            states.extend(
                buttons
                    .iter()
                    .map(|button| (apply_button(cur, button), step + 1)),
            );
        }
    }

    seen_nums.iter().sum()
}

pub fn part2(buttons: &[Button]) -> u32 {
    let mut states = VecDeque::from([0]);
    let mut seen_nums = HashSet::new();

    while let Some(cur) = states.pop_front() {
        if seen_nums.insert(cur) {
            states.extend(buttons.iter().map(|button| apply_button(cur, button)));
        }
    }

    seen_nums.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

        assert_eq!(
            parse(input),
            vec![
                Button::Add(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace(1, 9),
                Button::Oct,
                Button::Bksp,
            ]
        )
    }

    #[test]
    fn test_apply_button() {
        let test_cases = [
            (0, vec![Button::Add(3), Button::Add(3)], 33),
            (0, vec![Button::Mul(11)], 0),
            (123, vec![Button::Mul(11)], 1353),
            (118, vec![Button::Div(7), Button::Div(7)], 2),
            (101, vec![Button::Replace(1, 8)], 808),
            (0, vec![Button::Replace(0, 8)], 8),
            (123, vec![Button::Oct], 173),
            (123, vec![Button::Oct, Button::Oct], 255),
            (26, vec![Button::Bksp], 2),
            (26, vec![Button::Bksp, Button::Bksp], 0),
        ];

        for (start, buttons, result) in test_cases {
            let mut cur = start;
            for button in buttons {
                cur = apply_button(cur, &button);
            }

            assert_eq!(cur, result);
        }
    }

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

        assert_eq!(part1(&parse(input)), 4268);
    }

    #[test]
    fn test_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

        assert_eq!(part2(&parse(input)), 35332647);
    }
}
