#![allow(unused)]

/// Problem: https://leetcode.com/problems/container-with-most-water
///
/// Time complexity: O(n)
/// Space complexity: O(1)
///
/// Approach: 
/// Start from the opposite ends of an array.
/// Calculate the volume, keep the max value seen.
/// Move the shortest-value pointer.

struct Solution;

impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        if height.len() <= 1 {
            return 0;
        }

        let mut left_idx = 0;
        let mut right_idx = height.len() - 1;
        let mut max_volume = 0;

        while left_idx < right_idx {
            max_volume = max_volume
                .max(height[left_idx].min(height[right_idx]) * (right_idx - left_idx) as i32);

            if height[left_idx] < height[right_idx] {
                left_idx += 1;
            } else {
                right_idx -= 1;
            }
        }

        max_volume
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let h = vec![];
        let vol = Solution::max_area(h);
        assert_eq!(vol, 0, "empty array case 1");

        let h = vec![12];
        let vol = Solution::max_area(h);
        assert_eq!(vol, 0, "empty array case 2");

        let h = vec![1, 8, 6, 2, 5, 4, 8, 3, 7];
        let vol = Solution::max_area(h);
        assert_eq!(vol, 49, "first example case");
    }
}
