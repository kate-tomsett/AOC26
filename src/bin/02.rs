advent_of_code::solution!(2);

pub fn calc_one_instruction(
    current_waypoint: usize,
    next_waypoint: usize,
    num_waypoints: usize,
) -> usize {
    // (next_waypoint - current_waypoint) mod num_waypoints
    // we -1 and +1 so we get 6 distance when next_waypoint and current_waypoint are equal
    // we add num_waypoints at the beginning to not go negative and panic
    (num_waypoints + next_waypoint - current_waypoint - 1) % num_waypoints + 1
}

pub fn calc_total_distance(program: &[char], waypoints: &[char], num_waypoints: usize) -> usize {
    // take the program vector and take a 2 waypoint slice at a time 0->1, 1->2, 2->3 etc.
    // create a map of the distance between the current waypoint and the next waypoint.
    // sum up the distances in the map and return it
    program
        .windows(2)
        .map(|waypoints_pair| {
            let index_1 = waypoints
                .iter()
                .position(|&c| c == waypoints_pair[0])
                .unwrap();
            let index_2 = waypoints
                .iter()
                .position(|&c| c == waypoints_pair[1])
                .unwrap();
            calc_one_instruction(index_1, index_2, num_waypoints)
        })
        .sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    // we start at a red waypoint so add this to the beginning of the program
    let start_waypoint = 'r';
    let mut program: Vec<char> = input.trim().chars().collect();
    program.insert(0, start_waypoint);

    // waypoints is our infintely repeating waypoint pattern and will be our circular buffer used to calc distances between waypoints
    let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let num_waypoints = waypoints.len();

    // use our program and our circular buffer to calculate the total distance
    Some(calc_total_distance(&program, &waypoints, num_waypoints) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // we start at a red waypoint so add this to the beginning of the program
    let start_waypoint = 'r';
    let mut program: Vec<char> = input.trim().chars().collect();
    program.insert(0, start_waypoint);

    // waypoints is our infintely repeating waypoint pattern and will be our circular buffer used to calc distances between waypoints
    let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let num_waypoints = waypoints.len();

    // get the index of the stating waypoint
    let start_index = waypoints.iter().position(|&c| c == start_waypoint).unwrap();

    // sort the program (all except our starting waypoint) by priority order
    program[1..].sort_by_key(|&waypoint| {
        // we get the index of the current waypoint in the circular buffer for every waypoint in the program
        let current_waypoint_index = waypoints.iter().position(|&c| c == waypoint).unwrap();

        // we calcualte a priority system based on the start index
        // the highest priority (0) is given to waypoints that are the same as the starting waypoint
        // other waypoints are then sorted by how far they are from the start, the further the better
        // this is decreasing so the last element of waypoints gets the next highest priority (1) as we do
        // num_waypoints - current_index and so on. Therefore the second waypoint in the buffer is given lowest priority (5)
        (start_index + num_waypoints - current_waypoint_index) % num_waypoints
    });

    //println!("Sorted program is {:?}",program);

    // use our rearranged program and our circular buffer to calculate the total distance
    Some(calc_total_distance(&program, &waypoints, num_waypoints) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let example_text = advent_of_code::template::read_file_part("examples", DAY, 1);
        let example_vec: Vec<&str> = example_text.lines().collect();
        assert_eq!(part_one(example_vec[0]), Some(16));
        assert_eq!(part_one(example_vec[1]), Some(11));
        assert_eq!(part_one(example_vec[2]), Some(30));
        assert_eq!(part_one(example_vec[3]), Some(35));
    }

    #[test]
    fn test_part_two() {
        let example_text = advent_of_code::template::read_file_part("examples", DAY, 2);
        let example_vec: Vec<&str> = example_text.lines().collect();
        assert_eq!(part_two(example_vec[0]), Some(32));
        assert_eq!(part_two(example_vec[1]), Some(33));
        assert_eq!(part_two(example_vec[2]), Some(55));
        assert_eq!(part_two(example_vec[3]), Some(103));
    }
}
