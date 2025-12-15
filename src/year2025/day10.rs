use std::{cmp::min, u32};

use z3::{Optimize, SatResult, ast::Int};

pub struct Machine {
    // A bitfield representing the states of the lights
    lights: u16,
    buttons: Vec<Button>,
    joltages: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Button {
    lights: u16,
    joltages: Vec<u8>,
}

pub fn parse(data: &str) -> Vec<Machine> {
    data.lines()
        .map(|l| {
            let mut words = l.split_ascii_whitespace();
            let lights = words
                .next()
                .map(|w| w.strip_prefix('[').unwrap().strip_suffix(']').unwrap())
                .map(|w| {
                    let mut lights = 0;
                    for (i, c) in w.chars().enumerate() {
                        let bit = match c {
                            '.' => 0,
                            '#' => 1,
                            _ => unreachable!("invalid character in indicator panel: {}", c),
                        };

                        lights |= bit << i;
                    }

                    lights
                })
                .unwrap();

            let mut buttons = vec![];
            let mut joltages = vec![];
            for word in words {
                if word.starts_with('{') {
                    word.strip_prefix('{')
                        .unwrap()
                        .strip_suffix('}')
                        .unwrap()
                        .split(',')
                        .map(|x| x.parse().unwrap())
                        .for_each(|x| joltages.push(x));
                    continue;
                }

                let mut button_lights = 0;
                let mut button_joltages = vec![];
                word.strip_prefix('(')
                    .unwrap()
                    .strip_suffix(')')
                    .unwrap()
                    .split(',')
                    .map(|x| x.parse::<u8>().unwrap())
                    .for_each(|x| {
                        button_lights |= 1 << x;
                        button_joltages.push(x);
                    });

                buttons.push(Button {
                    lights: button_lights,
                    joltages: button_joltages,
                });
            }

            Machine {
                lights,
                buttons,
                joltages,
            }
        })
        .collect()
}

impl Machine {
    fn indicator_presses(&self) -> u32 {
        fn num_presses(
            expected_lights: u16,
            cur_lights: u16,
            buttons: &[Button],
            presses: u32,
        ) -> u32 {
            if cur_lights == expected_lights {
                presses
            } else if buttons.len() == 0 {
                u32::MAX
            } else {
                min(
                    // Don't press the button
                    num_presses(expected_lights, cur_lights, &buttons[1..], presses),
                    // Press the button
                    num_presses(
                        expected_lights,
                        cur_lights ^ buttons[0].lights,
                        &buttons[1..],
                        presses + 1,
                    ),
                )
            }
        }

        num_presses(self.lights, 0, &self.buttons, 0)
    }

    fn joltage_presses(&self) -> u64 {
        let coeffs = self
            .buttons
            .iter()
            .enumerate()
            .map(|(i, _)| Int::fresh_const(&format!("c{}", i)))
            .collect::<Vec<_>>();

        let solver = Optimize::new();
        for coeff in &coeffs {
            solver.assert(&coeff.ge(0));
        }

        for (i, joltage) in self.joltages.iter().enumerate() {
            let mut relevant_buttons = self
                .buttons
                .iter()
                .enumerate()
                .filter(|(_, b)| b.joltages.iter().position(|x| *x as usize == i).is_some())
                .map(|(j, _)| j);

            let mut joltage_sum = coeffs[relevant_buttons.next().unwrap()].clone();
            for b in relevant_buttons {
                joltage_sum += coeffs[b].clone();
            }

            solver.assert(&joltage_sum.eq(*joltage));
        }

        solver.minimize(&coeffs.iter().sum::<Int>());
        assert_eq!(solver.check(&[]), SatResult::Sat);
        solver
            .get_model()
            .unwrap()
            .eval(&coeffs.iter().sum::<Int>(), false)
            .map(|i| i.as_u64())
            .flatten()
            .unwrap()
    }
}

pub fn part1(machines: &[Machine]) -> u32 {
    machines.iter().map(|m| m.indicator_presses()).sum()
}

pub fn part2(machines: &[Machine]) -> u64 {
    machines.iter().map(|m| m.joltage_presses()).sum()
}
