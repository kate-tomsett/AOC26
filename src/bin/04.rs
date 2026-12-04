use std::collections::{HashMap, HashSet};

advent_of_code::solution!(4);

// checks if there is a set of instructions this length that can be repeated to print this barcode
fn is_valid_instruction_set(barcode: &[char], potential_length: usize) -> bool {
    let mut instructions: HashMap<usize, char> = HashMap::new();

    // loop over every colour in the barcode.
    for (colour_index, &colour) in barcode.iter().enumerate() {
        // if this colour is a ? then any colour can be printed here so doesn't stop this instruction set from working
        if colour == '?' {
            continue;
        }

        // this gives us which index in to the repeating instruction set would print this colour in the barcode
        let instruction_index = colour_index % potential_length;

        // if this slot in the instruction set doesn't already have a colour to print, then use the current colour
        // if this slot in the instruction set does have a colour, then return it.
        let colour_in_instruction = *instructions.entry(instruction_index).or_insert(colour);

        // this repeating instruction set wouldn't work if it printed a colour that doesn't match this colour in the barcode
        if colour_in_instruction != colour {
            return false;
        }
    }

    // we have made it here if all colours in our barcode match those given if this instruction set were to repeat
    true
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total_num_instructions = 0;

    for line in input.trim().lines() {
        // for every line in the input, get a vector of chars (colours) for the barcode
        let barcode: Vec<char> = line.chars().collect();

        // get the number of unique colours (non ?). This is the minimum number of instructions needed to reprint this barcode
        let unique_count = barcode
            .iter()
            .filter(|&&colour| colour != '?')
            .collect::<HashSet<_>>()
            .len();

        // this is a minimum of 1 instruction as '?????' only needs 1 instruction repeated
        let mut num_instructions = unique_count.max(1);

        // check if there is a valid instruction set that is this length that can be repeated to print the barcode
        // if there isn't one, then we increase the length of the instruction set
        while !is_valid_instruction_set(&barcode, num_instructions) {
            num_instructions += 1;
        }

        // sum total number of instructions needed to reprint each barcode
        total_num_instructions += num_instructions;
    }

    Some(total_num_instructions as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // filter the new lines out of the input to get one long vector of chars (colours) in this barcode
    let full_barcode: Vec<char> = input.chars().filter(|&colour| colour != '\n').collect();

    // get the number of unique colours (non ?). This is the minimum number of instructions needed to reprint this barcode
    let unique_count = full_barcode
        .iter()
        .filter(|&&colour| colour != '?')
        .collect::<HashSet<_>>()
        .len();

    // this is a minimum of 1 instruction as '?????' only needs 1 instruction repeated
    let mut total_num_instructions = unique_count.max(1);

    // check if there is a valid instruction set that is this length that can be repeated to print the barcode
    // if there isn't one, then we increase the length of the instruction set
    while !is_valid_instruction_set(&full_barcode, total_num_instructions) {
        total_num_instructions += 1;
    }

    // return the final number of instructions needed to reprint this barcode
    Some(total_num_instructions as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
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
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(
            result,
            Some(16),
            "Test for part two failed: expected {:?} got {:?}",
            Some(16),
            result
        );
    }
}
