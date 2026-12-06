use std::collections::HashMap;

use itertools::{Itertools, repeat_n};
use regex::Regex;
advent_of_code::solution!(5);

fn handle_num (mut current_screen: Vec<char>, addition: char) -> Vec<char> {
    if current_screen == ['0'] {
        current_screen[0] = addition;
    } else {
        current_screen.push(addition);
    }
    current_screen
}

fn handle_mul(current_screen: Vec<char>, multiplication: char) -> Vec<char> {
    let multiplication_num = multiplication.to_digit(10).unwrap();
    let screen_num = current_screen.iter().collect::<String>().parse().unwrap_or(0);
    return (screen_num * multiplication_num).to_string().chars().collect();
}

fn handle_div(current_screen: Vec<char>, division: char) -> Vec<char>{
    let division_num = division.to_digit(10).unwrap();
    if division_num == 0 {
        return current_screen; // Prevent divide-by-zero panic
    }
    let screen_num = current_screen.iter().collect::<String>().parse().unwrap_or(0);
    return (screen_num / division_num).to_string().chars().collect();
}

fn handle_back(mut current_screen: Vec<char>) -> Vec<char>
{
    current_screen.pop();
    if current_screen.is_empty() {
        current_screen.push('0');
    }
    current_screen
}

fn handle_oct(mut current_screen: Vec<char>) -> Vec<char>{
    let num: u64 = current_screen.iter().collect::<String>().parse().unwrap_or(0);
    current_screen = format!("{num:o}").chars().collect();
    current_screen
}

fn handle_convert(mut current_screen: Vec<char>, convert_from: char, convert_to: char) -> Vec<char>
{
    for c in current_screen.iter_mut() {
        if *c == convert_from {
            *c = convert_to;
        }
    }
    current_screen
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|s| s.trim_matches(&['[', ']'][..]))
        .collect();

    let button_combos: Vec<Vec<&str>> = (0..=3)
        .flat_map(|len| repeat_n(buttons.iter().copied(), len).multi_cartesian_product())
        .collect();

    let re_num = Regex::new(r"^(\d+)$").unwrap();
    let re_mul = Regex::new(r"^\*(\d+)$").unwrap();
    let re_back = Regex::new(r"^bksp$").unwrap();
    let re_oct = Regex::new(r"^oct$").unwrap();
    let re_div = Regex::new(r"^\/(\d+)$").unwrap();
    let re_convert = Regex::new(r"^(\d+)->(\d+)$").unwrap();

    let mut solutions: HashMap<u64, Vec<&str>> = HashMap::new();

    for combo in button_combos {
        let mut current_time = vec!['0'];
        
        for button in &combo {
            if let Some(contents) = re_num.captures(button){
                let n: char = contents[1].chars().next().unwrap();
                current_time = handle_num(current_time,n);
                //println!("Will add digit {:?}. New screen {:?}",n,current_time);
            }
            else if let Some(contents) = re_mul.captures(button){
                let n: char = contents[1].chars().next().unwrap();
                current_time = handle_mul(current_time, n);
                //println!("Will multiply by digit {:?}. New screen {:?}",n,current_time);
            }
            else if let Some(_contents) = re_back.captures(button) {
                current_time = handle_back(current_time);
                //println!("Will backspace. New screen {:?}",current_time);
            }
            else if let Some(_contents) = re_oct.captures(button) {
                current_time = handle_oct(current_time);
                //println!("Will convert to oct. New screen {:?}",current_time);
            }
            else if let Some(contents) = re_div.captures(button) {
                let n: char = contents[1].chars().next().unwrap();
                current_time = handle_div(current_time,n);
                //println!("Will divide by {:?}. New screen {:?}",n,current_time);
            }
            else if let Some(contents) = re_convert.captures(button) {
                let n1: char = contents[1].chars().next().unwrap();
                let n2: char = contents[2].chars().next().unwrap();
                current_time = handle_convert(current_time, n1, n2);
                //println!("Will convert {:?} into {:?}. New screen {:?}",n1,n2,current_time);
            }
            else {
                current_time = vec!['0'];
            }
            
        }

        let num_str: String = current_time.iter().collect();
        if let Ok(num) = num_str.parse::<u64>() {
            solutions.entry(num).or_insert(combo);
        }
    }

    let total_sum: u64 = solutions.keys().sum();
    Some(total_sum)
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
        assert_eq!(result, Some(4268));
        //assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
