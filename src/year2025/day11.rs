use std::collections::HashMap;

pub fn parse<'a>(data: &'a str) -> HashMap<&'a str, Vec<&'a str>> {
    let mut map = HashMap::new();
    data.lines().for_each(|l| {
        let (from, to) = l.split_once(": ").unwrap();
        let to_split = to.split_ascii_whitespace().collect();
        map.insert(from, to_split);
    });

    map
}

fn paths<'a>(from: &'a str, to: &str, cables: &'a HashMap<&'a str, Vec<&str>>) -> u64 {
    fn inner<'a>(
        from: &'a str,
        to: &str,
        cables: &'a HashMap<&'a str, Vec<&str>>,
        cache: &mut HashMap<&'a str, u64>,
    ) -> u64 {
        if from == to {
            return 1;
        }
        if let Some(&paths) = cache.get(from) {
            return paths;
        }

        let num_paths = if let Some(next_cables) = cables.get(from) {
            next_cables
                .iter()
                .map(|next| inner(next, to, cables, cache))
                .sum()
        } else {
            0
        };

        cache.insert(from, num_paths);
        num_paths
    }

    // This function is never called with the same end points twice,
    // so there's no need to keep the cache around
    let mut cache = HashMap::new();
    inner(from, to, cables, &mut cache)
}

fn can_reach(from: &str, to: &str, cables: &HashMap<&str, Vec<&str>>) -> bool {
    if from == to {
        true
    } else {
        if let Some(next_cables) = cables.get(from) {
            next_cables.iter().any(|next| can_reach(next, to, cables))
        } else {
            false
        }
    }
}

pub fn part1<'a>(cables: &HashMap<&'a str, Vec<&'a str>>) -> u64 {
    paths("you", "out", cables)
}

pub fn part2<'a>(cables: &HashMap<&'a str, Vec<&'a str>>) -> u64 {
    // There can't be any cycles in the graph, so the path is either
    // svr -> dac -> fft -> out
    // or...
    // svr -> fft -> dac -> out
    // Since there's only 2, I may as well just write both

    // dac comes before fft in the path
    if can_reach("dac", "fft", cables) {
        let svr_dac = paths("svr", "dac", cables);
        let dac_fft = paths("dac", "fft", cables);
        let fft_out = paths("fft", "out", cables);

        svr_dac * dac_fft * fft_out
    }
    // fft comes before dac in the path
    else {
        let svr_fft = paths("svr", "fft", cables);
        let fft_dac = paths("fft", "dac", cables);
        let dac_out = paths("dac", "out", cables);

        svr_fft * fft_dac * dac_out
    }
}
