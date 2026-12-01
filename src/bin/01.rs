advent_of_code::solution!(1);
use std::collections::HashMap;

pub fn multiply_min_max_n_values(input: &str, n: usize, descending: bool) -> Option<u64> {
    // split input by line
    // parses line as u64 ID
    // accumulates each ID into a HashMap
    // key: ID, value: frequency count of that ID
    let frequency_counts: HashMap<u64, i32> = input
        .lines()
        .filter_map(|line| line.trim().parse::<u64>().ok())
        .fold(HashMap::new(), |mut map: HashMap<u64, i32>, id| {
            *map.entry(id).or_insert(0) += 1;
            map
        });

    // collect our map of IDs and frequency counts into a vector
    let mut sorted_counts: Vec<(u64, i32)> = frequency_counts.into_iter().collect();

    // sort this vector by the count value into ascending
    // sort unstable doesn't guarantee original order of equal counts, but is quicker
    sorted_counts.sort_unstable_by_key(|&(_, count)| count);
    // if we want descending order, reverse the vector
    if descending {
        sorted_counts.reverse();
    }

    // take the first n values in our sorted vector and multiply them together using reduce
    sorted_counts
        .into_iter()
        .take(n)
        .map(|(count, _)| count)
        .reduce(|running_sum, count| running_sum * count)
}

pub fn part_one(input: &str) -> Option<u64> {
    let result = multiply_min_max_n_values(input, 3, true);
    #[cfg(debug_assertions)]
    println!("Result for part 1: {}", result.unwrap());
    result
}

pub fn part_two(input: &str) -> Option<u64> {
    let result = multiply_min_max_n_values(input, 3, false);
    #[cfg(debug_assertions)]
    println!("Result for part 2: {}", result.unwrap());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
