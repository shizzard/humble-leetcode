#![allow(unused)]

/// Problem: https://leetcode.com/problems/remove-duplicates-from-sorted-array
///
/// Time complexity: O(n)
/// Space complexity: O(1)
///
/// Approach: Scan the array from the start and copy unique values in order, keeping track of the
/// unique values array length.

struct Solution;

impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.len() <= 1 {
            return nums.len() as i32;
        }

        let mut k = 0;

        for idx in 1..nums.len() {
            if nums[k] != nums[idx] {
                k += 1;
                nums[k] = nums[idx];
            }
        }
        (k + 1) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let mut nums = vec![];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(k, 0, "empty array case");

        let mut nums = vec![1,1,2];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(k, 2, "first example case");
        assert!(nums[..(k as usize)].is_sorted());

        let mut nums = vec![0,0,1,1,1,2,2,3,3,4];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(k, 5, "second example case");
        assert!(nums[..(k as usize)].is_sorted());
    }
}
