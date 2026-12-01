use std::collections::{BinaryHeap, HashMap};

pub fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

#[derive(PartialEq, Eq)]
struct HeapEntry {
    id: u32,
    freq: i32,
}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.freq.cmp(&other.freq)
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.freq.partial_cmp(&other.freq)
    }
}

fn get_counts(ids: &[u32]) -> HashMap<u32, i32> {
    let mut counts = HashMap::new();
    for &id in ids {
        counts
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    counts
}

fn id_product(counts: &mut HashMap<u32, i32>, n: usize, reverse: bool) -> u32 {
    let mut heap: BinaryHeap<HeapEntry> = BinaryHeap::new();
    for (id, freq) in counts.drain() {
        heap.push(HeapEntry {
            id,
            freq: if reverse { -freq } else { freq },
        });
    }

    let mut product = 1;
    for _ in 0..n {
        let id = heap.pop().unwrap().id;
        product *= id;
    }

    product
}

pub fn part1(ids: &[u32]) -> u32 {
    let mut counts = get_counts(ids);
    id_product(&mut counts, 3, false)
}

pub fn part2(ids: &[u32]) -> u32 {
    let mut counts = get_counts(ids);
    id_product(&mut counts, 3, true)
}
