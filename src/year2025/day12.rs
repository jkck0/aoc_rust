#[derive(Debug)]
pub struct Input {
    presents: Vec<Present>,
    regions: Vec<Region>,
}

// No width and height, they're all 3x3
#[derive(Debug)]
struct Present {
    data: Vec<u8>,
}

#[derive(Debug)]
struct Region {
    width: u16,
    height: u16,
    presents: Vec<u16>,
}

pub fn parse(data: &str) -> Input {
    let mut presents = vec![];
    let mut regions = vec![];

    let mut lines = data.lines().filter(|l| l.len() > 0);
    while let Some(line) = lines.next() {
        // The line is the header of a present
        if line.chars().nth(1).unwrap() == ':' {
            let mut present_data = Vec::with_capacity(9);
            for _ in 0..3 {
                present_data.extend(lines.next().unwrap().as_bytes());
            }

            presents.push(Present { data: present_data })
        }
        // The line is a region
        else {
            let (dimensions, present_list) = line.split_once(": ").unwrap();
            let (width, height) = dimensions
                .split_once('x')
                .map(|(w, h)| (w.parse().unwrap(), h.parse().unwrap()))
                .unwrap();
            let presents = present_list
                .split(' ')
                .map(|x| x.parse().unwrap())
                .collect();

            regions.push(Region {
                width,
                height,
                presents,
            });
        }
    }

    Input { presents, regions }
}

pub fn part1(input: &Input) -> u16 {
    let present_sizes = input
        .presents
        .iter()
        .map(|p| p.data.iter().filter(|c| **c == b'#').count() as u16)
        .collect::<Vec<_>>();

    let mut valid_regions = 0;
    for region in &input.regions {
        // The absolute minimum area that the presents could take up, ignoring
        // all practical packing considerations
        let minimum_area = region
            .presents
            .iter()
            .zip(present_sizes.iter())
            .map(|(count, size)| size * count)
            .sum();

        // The maximum area that could be covered by the presents (i.e. if they don't overlap)
        let maximum_area = 9 * region.presents.iter().sum::<u16>();
        let region_area = region.height * region.width;

        if region_area < minimum_area {
            continue;
        }
        // Round down the width and height to the nearest multiple of 3 to remove area
        // that cannot be taken up by presents
        else if (region.width / 3 * 3) * (region.height / 3 * 3) >= maximum_area {
            valid_regions += 1;
            continue;
        } else {
            panic!("you should probably actually implement the packing algorithm");
        }
    }

    valid_regions
}

pub fn part2(_: &Input) -> &str {
    "N/A"
}
