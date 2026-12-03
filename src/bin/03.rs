advent_of_code::solution!(3);

// part 1 & 2
// if the two trees are on the same row, we are checking for a non-rotated 'flat' square
// if we are checking for a flat square (difference in row is 0) then tree1->tree2 is the square's TOP edge
// the column would increase as the second tree is further along the row than the first tree

// part 2 only
// when we are checking for rotated sqaures, only check this pair if tree1->tree2 is the square's TOP RIGHT edge
// therefore tree1 is the top point, tree2 is the right point
// this stops the same square being counted twice
// if this is the top right edge of a square, the difference in row would increase (tree2 is below tree1)
// and the difference in column would increase (tree2 is to the right of tree 1)
fn is_square_with_rotated(
    tree_coords: &[(isize, isize)],
    (tree1_row, tree1_col): (isize, isize),
    (tree2_row, tree2_col): (isize, isize),
    check_rotated: bool,
) -> bool {
    // get the distance between the rows and cols of this tree pair
    let (delta_row, delta_col) = (tree2_row - tree1_row, tree2_col - tree1_col);

    // see comment above function for how we are confirming if we want to check if this tree pair makes a square
    let check_if_square = ((delta_row == 0) || (check_rotated && delta_row > 0)) && (delta_col > 0);

    // if we are checking this pair, check if the missing two points of the square are trees.
    check_if_square
    // if flat square, this is the bottom left point 
    // if rotated sqare, this is the left point
    && tree_coords
        .binary_search(&(tree1_row + delta_col, tree1_col - delta_row))
        .is_ok()
    // if flat square, this is the bottom right point
    // if rotated square, this is the bottom point
    && tree_coords
        .binary_search(&(tree2_row + delta_col, tree2_col - delta_row))
        .is_ok()
}

pub fn part_one_and_two(input: &str, part: u8) -> Option<u64> {
    // Only check for rotated squares in part 2
    let check_rotated = part == 2;

    // get a vector of row and col pairs for each tree in input
    let tree_coords: Vec<(isize, isize)> = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            // filter_map returns an Option so use then_some to return an Option
            // we use move as row is borrowed by the inner loop (filter_map). dangling pointer otherwise.
            line.chars().enumerate().filter_map(move |(col, char)| {
                (char == '#').then_some((row as isize, col as isize))
            })
        })
        .collect();

    // get the total number of squares in the input. Either with or without rotated squares.
    let num_squares: usize = tree_coords
        .iter()
        .enumerate()
        // loop over each tree in the vector and take a pair of it (tree1) and each tree beyond it (tree2)
        .map(|(tree1_index, &tree1)| {
            tree_coords[tree1_index + 1..]
                .iter()
                // check if that pair of trees in the vector makes a square
                .filter(|&&tree2| is_square_with_rotated(&tree_coords, tree1, tree2, check_rotated))
                // count the number of squares this tree (tree1) creates
                .count()
        })
        // count total number of squares
        .sum();

    Some(num_squares as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    // will check for flat squares only
    part_one_and_two(input, 1)
}

pub fn part_two(input: &str) -> Option<u64> {
    // will check for flat and rotated squares
    part_one_and_two(input, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let example_text = advent_of_code::template::read_file_part("examples", DAY, 1);
        let example_blocks: Vec<&str> = example_text.split("\n\n").collect();
        let solutions = vec![1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        assert_eq!(
            example_blocks.len(),
            solutions.len(),
            "Part 1: Test input and test solutions don't match up"
        );
        for block_index in 0..example_blocks.len() {
            let result = part_one(&example_blocks[block_index]);
            assert_eq!(
                result,
                Some(solutions[block_index]),
                "Part 1: Failed on block {}. Expected {}. Got {:?}",
                block_index,
                solutions[block_index],
                result
            );
        }
    }

    #[test]
    fn test_part_two() {
        let example_text = advent_of_code::template::read_file_part("examples", DAY, 2);
        let example_blocks: Vec<&str> = example_text.split("\n\n").collect();
        let solutions = vec![1, 1, 1, 1, 6, 6, 5, 196];
        assert_eq!(
            example_blocks.len(),
            solutions.len(),
            "Part 2: Test input and test solutions don't match up"
        );
        for block_index in 0..example_blocks.len() {
            let result = part_two(&example_blocks[block_index]);
            assert_eq!(
                result,
                Some(solutions[block_index]),
                "Part 2: Failed on block {}. Expected {}. Got {:?}",
                block_index,
                solutions[block_index],
                result
            );
        }
    }
}

// ORIGINALLY USED FOR PART 1
// Then realised I could use part 2 for part 1 too.
// fn is_square(
//     tree_cols_per_rows: &[Vec<usize>],
//     start_row: usize,
//     left_column: usize,
//     right_column: usize
// ) -> bool {
//     // we know we have trees in two columns of this starting row
//     // if there are trees in the correct two columns of the correct end row, we have a square
//     // end row to check is distance between the two columns below the starting row
//     let bottom_row = start_row + (right_column - left_column);

//     // .get returns that row, is_some_and checks that row exists, and that the following requirements are met.
//     // check that the row contains the correct left and right column to form a square
//     tree_cols_per_rows
//         .get(bottom_row)
//         .is_some_and(|bottom_cols| {
//             bottom_cols.binary_search(&left_column).is_ok()
//                 && bottom_cols.binary_search(&right_column).is_ok()
//         })
// }

// ORIGINALLY USED FOR PART 1
// Then realised I could use part 2 for part 1 too.
// This was faster but I enjoy using the same function for 1 and 2.
// pub fn part_one(input: &str) -> Option<u64> {
//     // a vector of which columns have a tree in that row
//     let cols_with_trees_per_row: Vec<Vec<usize>> = input
//         .lines()
//         .map(|line| {
//             line.chars()
//                 .enumerate()
//                 .filter_map(|(col, char)| (char == '#').then_some(col))
//                 .collect()
//         })
//         .collect();

//     // get number of squares in forest
//     let num_squares: usize = cols_with_trees_per_row
//         .iter()
//         .enumerate()
//         // loop over each row in the vector. this will be our top row of the potential square
//         .map(|(start_row, cols)| {
//             cols.iter()
//                 // loop over each column that has a tree for that row. this will be the left column of our potential square
//                 .map(|&left_column| {
//                     cols.iter()
//                         // map a right column for the potential square with the left column (both columns have trees for this row)
//                         // check if there is a tree in both of these columns for the bottom row of this potential square
//                         .filter(|&&right_column| {
//                             right_column > left_column
//                                 && is_square(
//                                     &cols_with_trees_per_row,
//                                     start_row,
//                                     left_column,
//                                     right_column,
//                                 )
//                         })
//                         .count()
//                 })
//                 // sum the number of squares derived from this row
//                 .sum::<usize>()
//         })
//         // sum the total number of squares in all rows
//         .sum::<usize>();

//     Some(num_squares as u64)
// }
