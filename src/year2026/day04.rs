pub fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn instructions(barcode: &str) -> u32 {
    let requirements = barcode
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        .collect::<Vec<_>>();

    for size in 1..barcode.len() {
        if can_make_instructions(size, &requirements) {
            return size as u32;
        }
    }

    barcode.len() as u32
}

fn can_make_instructions(size: usize, requirements: &[(usize, char)]) -> bool {
    let mut instrs = vec!['?'; size];
    for (i, c) in requirements {
        let existing = instrs[i % size];
        if existing == '?' {
            instrs[i % size] = *c;
        } else if existing != *c {
            return false;
        }
    }

    true
}

pub fn part1(barcodes: &[&str]) -> u32 {
    barcodes.iter().map(|barcode| instructions(barcode)).sum()
}

pub fn part2(barcodes: &[&str]) -> u32 {
    let correct_barcode = barcodes.concat();
    instructions(&correct_barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(
            parse(input),
            vec![
                "rgbrgbrgbr",
                "?rv",
                "o??v???y",
                "??bg?v??",
                "??b?????",
                "???"
            ]
        );
    }

    #[test]
    fn test_part1() {
        let test_cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (barcode, instrs) in test_cases {
            assert_eq!(instructions(barcode), instrs);
        }
    }

    #[test]
    fn test_part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

        assert_eq!(part2(&parse(input)), 16);
    }
}
