#![allow(unused)]

/// Problem: https://leetcode.com/problems/3sum-closest/
///
/// Time complexity: O(n * log(n) + n^2)
/// Space complexity: O(1)
///
/// Approach: Similar to 3sum problem, but instead of finding the exact sum, we find the closest sum.

struct Solution;

use std::cmp::Ordering;
impl Solution {
    pub fn three_sum_closest(mut nums: Vec<i32>, target: i32) -> i32 {
        if nums.len() < 2 {
            return 0;
        }

        nums.sort_unstable();
        let mut solution = nums[0] + nums[1] + nums[2];

        for fixed_point_idx in 0..(nums.len() - 2) {
            if fixed_point_idx > 0 && nums[fixed_point_idx - 1] == nums[fixed_point_idx] {
                // skip duplicate fixed point
                continue;
            }

            let min_fixed_point_sum = nums[fixed_point_idx] + nums[fixed_point_idx + 1] + nums[fixed_point_idx + 2];
            if min_fixed_point_sum > target {
                // three smallest numbers are greater than target
                if (min_fixed_point_sum - target).abs() < (solution - target).abs() {
                    solution = min_fixed_point_sum;
                }
                break;
            }

            let max_fixed_point_sum = nums[fixed_point_idx] + nums[nums.len() - 1] + nums[nums.len() - 2];
            if max_fixed_point_sum < target {
                // three largest numbers are less than target
                if (max_fixed_point_sum - target).abs() < (solution - target).abs() {
                    solution = max_fixed_point_sum;
                }
                continue;
            }

            let mut left_candidate_idx = fixed_point_idx + 1;
            let mut right_candidate_idx = nums.len() - 1;

            while left_candidate_idx < right_candidate_idx {
                let fixed_point = nums[fixed_point_idx];
                let left_candidate = nums[left_candidate_idx];
                let right_candidate = nums[right_candidate_idx];
                let sum = fixed_point + left_candidate + right_candidate;
                if (sum - target).abs() < (solution - target).abs() {
                    solution = sum;
                }
                match sum.cmp(&target) {
                    Ordering::Less => left_candidate_idx += 1,
                    Ordering::Equal => return solution,
                    Ordering::Greater => right_candidate_idx -= 1,
                }
            }
        }

        solution
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        // Empty array case
        let nums = vec![];
        let target = 0;
        let solution = Solution::three_sum_closest(nums, target);
        assert_eq!(solution, 0);

        // Single element case
        let nums = vec![1];
        let target = 0;
        let solution = Solution::three_sum_closest(nums, target);
        assert_eq!(solution, 0);

        // Example 1
        let nums = vec![-1, 2, 1, -4];
        let target = 1;
        let solution = Solution::three_sum_closest(nums, target);
        assert_eq!(solution, 2);

        // Example 2
        let nums = vec![0, 0, 0];
        let target = 1;
        let solution = Solution::three_sum_closest(nums, target);
        assert_eq!(solution, 0);

        // Example 3
        let nums = vec![4, 0, 5, -5, 3, 3, 0, -4, -5];
        let target = -2;
        let solution = Solution::three_sum_closest(nums, target);
        assert_eq!(solution, -2);

    }
}
