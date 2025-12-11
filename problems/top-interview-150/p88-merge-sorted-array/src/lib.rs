#![allow(unused)]

/// Problem: https://leetcode.com/problems/merge-sorted-array/description
///
/// Time complexity: O(m+n)
/// Space complexity: O(1)
///
/// Approach: Scan from the end of arrays and copy elements in order.

struct Solution;

impl Solution {
    pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
        let (mut m, mut n) = (m as usize, n as usize);

        while n > 0 {
            if m > 0 && nums1[m - 1] > nums2[n - 1] {
                nums1[m + n - 1] = nums1[m - 1];
                m -= 1;
            } else {
                nums1[m + n - 1] = nums2[n - 1];
                n -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let mut nums1: Vec<i32> = vec![0];
        let mut nums2: Vec<i32> = vec![1];
        Solution::merge(&mut nums1, 0, &mut nums2,1);
        assert_eq!(vec![1], nums1);

        let mut nums1: Vec<i32> = vec![1];
        let mut nums2: Vec<i32> = vec![];
        Solution::merge(&mut nums1, 1, &mut nums2,0);
        assert_eq!(vec![1], nums1);

        let mut nums1 = vec![1,2,3,0,0,0];
        let mut nums2 = vec![1,2,3];
        Solution::merge(&mut nums1, 3, &mut nums2,3);
        assert_eq!(vec![1,1,2,2,3,3], nums1);
    }
}
