#![allow(unused)]

/// Problem: https://leetcode.com/problems/letter-combinations-of-a-phone-number/
///
/// Time complexity: O(4^n)
/// Space complexity: O(4^n)
///
/// Approach: Iterative approach, using a HashSet to store the combinations.
/// - initialize a HashSet with the combinations for the first digit;
/// - for each subsequent digit, iterate over the combinations and add the new characters to each combination;
/// - return the HashSet as a Vec<String>.

struct Solution;

use std::collections::{HashMap, HashSet};
impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        if digits.is_empty() {
            return vec![];
        }

        let phone_map = HashMap::from([
            ('2', vec!['a', 'b', 'c']),
            ('3', vec!['d', 'e', 'f']),
            ('4', vec!['g', 'h', 'i']),
            ('5', vec!['j', 'k', 'l']),
            ('6', vec!['m', 'n', 'o']),
            ('7', vec!['p', 'q', 'r', 's']),
            ('8', vec!['t', 'u', 'v']),
            ('9', vec!['w', 'x', 'y', 'z']),
        ]);

        let mut digits_iter = digits.chars();

        let mut combinations =
            HashSet::from_iter(phone_map.get(&digits_iter.next().unwrap()).unwrap().iter().map(ToString::to_string));

        for digit in digits_iter {
            let mut new_combinations = HashSet::new();
            let chars = phone_map.get(&digit).unwrap();
            for mut combination in combinations.drain() {
                for char in chars {
                    let mut combination = combination.clone();
                    combination.push(*char);
                    new_combinations.insert(combination);
                }
            }
            combinations = new_combinations;
        }

        combinations.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        // let digits = "".to_string();
        // let solution = Solution::letter_combinations(digits);
        // assert_eq!(solution.len(), 0);

        // let digits = "2".to_string();
        // let solution = Solution::letter_combinations(digits);
        // assert_eq!(solution.len(), 3);

        let digits = "23".to_string();
        let solution = Solution::letter_combinations(digits);
        assert_eq!(solution.len(), 9);
    }
}
