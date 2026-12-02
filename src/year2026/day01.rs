use std::collections::HashMap;

pub fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|l| l.parse().unwrap()).collect()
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

fn id_product(counts: &mut HashMap<u32, i32>, n: usize, smallest: bool) -> u32 {
    let mut pairs = counts.drain().collect::<Vec<_>>();

    // `select_nth_unstable(index)` finds what element of the slice would
    // be at the given index if the slice were sorted and returns it, along
    // with two slices, containing elements <= and >= the found element.
    // These slices are not sorted, but to calculate the product, they
    // don't need to be.
    let (ids, _, _) =
        pairs.select_nth_unstable_by_key(n, |&(_, freq)| if smallest { freq } else { -freq });
    ids.iter().map(|(id, _)| id).product()
}

pub fn part1(ids: &[u32]) -> u32 {
    let mut counts = get_counts(ids);
    id_product(&mut counts, 3, false)
}

pub fn part2(ids: &[u32]) -> u32 {
    let mut counts = get_counts(ids);
    id_product(&mut counts, 3, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        assert_eq!(
            parse(input),
            vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ]
        )
    }

    #[test]
    fn test_part1() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        assert_eq!(part1(&parse(input)), 186276);
    }

    #[test]
    fn test_part2() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        assert_eq!(part2(&parse(input)), 193050);
    }
}
