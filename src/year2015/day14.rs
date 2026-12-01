use std::cmp::min;

#[derive(Debug)]
pub struct Reindeer {
    flight_speed: u32,
    flight_time: u32,
    rest_time: u32,
}

impl Reindeer {
    pub fn flight_distance(&self, time: u32) -> u32 {
        let cycle_time = self.flight_time + self.rest_time;
        let num_cycles = time / cycle_time;

        let extra_time = time % cycle_time;
        let extra_flight_time = min(self.flight_time, extra_time);

        (num_cycles * self.flight_time + extra_flight_time) * self.flight_speed
    }

    pub fn is_moving(&self, time: u32) -> bool {
        let cycle_time = self.flight_time + self.rest_time;
        (time % cycle_time) < self.flight_time
    }
}

pub fn parse(data: &str) -> Vec<Reindeer> {
    data.lines()
        .map(|l| {
            let mut nums = l
                .split_ascii_whitespace()
                .filter_map(|w| w.parse::<u32>().ok());

            Reindeer {
                flight_speed: nums.next().unwrap(),
                flight_time: nums.next().unwrap(),
                rest_time: nums.next().unwrap(),
            }
        })
        .collect()
}

pub fn part1(input: &[Reindeer]) -> u32 {
    input.iter().map(|r| r.flight_distance(2503)).max().unwrap()
}

pub fn part2(input: &[Reindeer]) -> u32 {
    let mut distances = vec![0; input.len()];
    let mut scores = vec![0; input.len()];

    for t in 0..=2503 {
        for (i, reindeer) in input.iter().enumerate().filter(|(_, r)| r.is_moving(t)) {
            distances[i] += reindeer.flight_speed;
        }

        let leader = distances
            .iter()
            .enumerate()
            .max_by(|(_, d1), (_, d2)| d1.cmp(d2))
            .map(|(i, _)| i)
            .unwrap();
        scores[leader] += 1;
    }

    scores.into_iter().max().unwrap()
}
