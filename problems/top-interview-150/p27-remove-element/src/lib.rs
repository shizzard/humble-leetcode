#![allow(unused)]

/// Problem: https://leetcode.com/problems/remove-element/description
///
/// Time complexity: O(n)
/// Space complexity: O(1)
///
/// Approach: Copy the elements from the end of an array in place of found target values.

struct Solution;

impl Solution {
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        if nums.len() == 0 {
            return 0;
        }

        let mut right_idx = nums.len() - 1;
        let mut left_idx = 0;

        while left_idx < right_idx {
            if nums[left_idx] == val {
                nums[left_idx] = nums[right_idx];
                right_idx -= 1;
            } else {
                left_idx += 1;
            }
        }

        // Special terminator case: check the last value in the point where indices meet 
        // (left_idx == right_idx); at this point all values to the right are guaranteed to be equal
        // to the target value.
        // If the current value is equal to the target value, just decrement the right_idx value.
        if nums[right_idx] == val {
            right_idx -= 1;
        }

        (right_idx + 1) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let mut nums = vec![];
        let k = Solution::remove_element(&mut nums, 0);
        assert_eq!(k, 0, "empty array case");
        assert_eq!(nums, vec![], "empty array case");

        let mut nums = vec![3,2,2,3];
        let k = Solution::remove_element(&mut nums, 3);
        assert_eq!(k, 2, "first example case");
        assert!(!nums[..(k as usize)].contains(&3), "first example case");
    }
}
