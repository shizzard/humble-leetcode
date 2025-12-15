#![allow(unused)]

/// Problem: https://leetcode.com/problems/4sum/description/
///
/// Time complexity:
/// Space complexity:
///
/// Approach:

struct Solution;

use std::cmp::Ordering;
use std::collections::HashSet;

impl Solution {
    pub fn four_sum(mut nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        if nums.len() < 4 {
            return vec![];
        }

        nums.sort_unstable();
        let mut solutions: HashSet<Vec<i32>> = HashSet::new();

        for fixed_point1_idx in 0..(nums.len() - 3) {
            let fixed_point1 = nums[fixed_point1_idx];

            if fixed_point1_idx > 0 && nums[fixed_point1_idx - 1] == nums[fixed_point1_idx] {
                // skip duplicate fixed point
                continue;
            }

            let min_fixed_point1_sum =
                (fixed_point1 as i64) + (nums[fixed_point1_idx + 1] as i64) + (nums[fixed_point1_idx + 2] as i64) + (nums[fixed_point1_idx + 3] as i64);
            if min_fixed_point1_sum > (target as i64) {
                // four smallest numbers are greater than target
                break;
            }

            let max_fixed_point1_sum = (fixed_point1 as i64) + (nums[nums.len() - 1] as i64) + (nums[nums.len() - 2] as i64) + (nums[nums.len() - 3] as i64);
            if max_fixed_point1_sum < (target as i64) {
                // four largest numbers are less than target
                continue;
            }

            for fixed_point2_idx in (fixed_point1_idx + 1)..(nums.len() - 2) {
                let fixed_point2 = nums[fixed_point2_idx];

                if fixed_point2_idx > fixed_point1_idx + 1
                    && nums[fixed_point2_idx - 1] == nums[fixed_point2_idx]
                {
                    // skip duplicate fixed point
                    continue;
                }

                let min_fixed_point2_sum =
                    (fixed_point1 as i64) + (fixed_point2 as i64) + (nums[fixed_point2_idx + 1] as i64) + (nums[fixed_point2_idx + 2] as i64);
                if min_fixed_point2_sum > (target as i64) {
                    // four smallest numbers are greater than target
                    break;
                }

                let max_fixed_point2_sum =
                    (fixed_point1 as i64) + (fixed_point2 as i64) + (nums[nums.len() - 1] as i64) + (nums[nums.len() - 2] as i64);
                if max_fixed_point2_sum < (target as i64) {
                    // four largest numbers are less than target
                    continue;
                }

                let mut left_candidate_idx = fixed_point2_idx + 1;
                let mut right_candidate_idx = nums.len() - 1;

                while left_candidate_idx < right_candidate_idx {
                    let left_candidate = nums[left_candidate_idx];
                    let right_candidate = nums[right_candidate_idx];
                    let sum = (fixed_point1 as i64)
                        + (fixed_point2 as i64)
                        + (left_candidate as i64)
                        + (right_candidate as i64);
                    match sum.cmp(&(target as i64)) {
                        Ordering::Equal => {
                            solutions.insert(vec![
                                fixed_point1,
                                fixed_point2,
                                left_candidate,
                                right_candidate,
                            ]);
                            while left_candidate_idx < right_candidate_idx
                                && nums[left_candidate_idx] == left_candidate
                            {
                                left_candidate_idx += 1;
                            }
                            while left_candidate_idx < right_candidate_idx
                                && nums[right_candidate_idx] == right_candidate
                            {
                                right_candidate_idx -= 1;
                            }
                        }
                        Ordering::Less => left_candidate_idx += 1,
                        Ordering::Greater => right_candidate_idx -= 1,
                    }
                }
            }
        }

        solutions.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let nums = vec![0,0,0,1000000000,1000000000,1000000000,1000000000];
        let target = 1000000000;
        let solution = Solution::four_sum(nums, target);
        assert_eq!(dbg!(solution).len(), 1);
        
        let nums = vec![1, 0, -1, 0, -2, 2];
        let target = 0;
        let solution = Solution::four_sum(nums, target);
        assert_eq!(dbg!(solution).len(), 3,);

        let nums = vec![2, 2, 2, 2, 2];
        let target = 8;
        let solution = Solution::four_sum(nums, target);
        assert_eq!(dbg!(solution).len(), 1);

        let nums = vec![];
        let target = 0;
        let solution = Solution::four_sum(nums, target);
        assert_eq!(dbg!(solution).len(), 0);

        let nums = vec![1, 2, 3, 4, 5];
        let target = 10;
        let solution = Solution::four_sum(nums, target);
        assert_eq!(dbg!(solution).len(), 1);

        let nums = vec![1, 0, -1, 0, -2, 2];
        let target = 0;
        let solution = Solution::four_sum(nums, target);
        assert_eq!(dbg!(solution).len(), 3);
    }
}
