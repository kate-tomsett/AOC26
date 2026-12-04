use std::collections::{HashMap, HashSet};

advent_of_code::solution!(4);

struct LineData {
    original: Vec<char>,
    unique: Vec<char>,
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes: Vec<LineData> = input
        .lines()
        .map(|line| {
            let original: Vec<char> = line.chars().collect();
            let mut seen = HashSet::new();
            let unique: Vec<char> = original
                .iter()
                .copied()
                .filter(|&c| c != '?' && seen.insert(c))
                .collect();
            // get vector of barcodes in the input. Store original barcode and unique characters in a struct.
            LineData { original, unique }
        })
        .collect();

    let mut total = 0;

    for barcode in &barcodes {
        let mut num_instructions = barcode.unique.len();
        let mut satisfied = false;
        if num_instructions == 0 {
            satisfied = true;
            total = total + 1;
        }
        'outer: while !satisfied {
            let mut instructions: HashMap<usize, char> = HashMap::new();
            for (index, &ch) in barcode.original.iter().enumerate() {
                if ch == '?' {
                    continue;
                }
                let temp = index % num_instructions;
                let existing = *instructions.entry(temp).or_insert(ch);
                if existing != ch {
                    num_instructions += 1;
                    continue 'outer;
                }
            }
            satisfied = true;
            //println! {"For barcode {:?} I have found these instructions {:?} and num_instructions {}",barcode.original,instructions,num_instructions};
        }
        total = total + num_instructions;
    }

    Some(total as u64)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(
            result,
            Some(16),
            "Test for part one failed: expected {:?} got {:?}",
            Some(16),
            result
        );
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
