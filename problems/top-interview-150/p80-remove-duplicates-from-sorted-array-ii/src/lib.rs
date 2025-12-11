#![allow(unused)]

/// Problem: https://leetcode.com/problems/remove-duplicates-from-sorted-array-ii
///
/// Time complexity: O(n)
/// Space complexity: O(1)
///
/// Approach:
/// - set k=1 (second element of the array);
/// - iterate from idx=2 (third element of an array):
///     - if a[k-1] == a[idx], then a[k] == a[idx] (as array is sorted);
///       this means that a[k-1] value already represented two times in the array, and a[idx] is
///       the (at least) third appearance, and we ignore it and move to the next idx;
///     - if a[k-1] /= a[idx], then one of the following is true:
///         - 1) a[k-1] == a[k] (a[k] element appears twice in a[0..k]);
///         - 2) a[k-1] /= a[k] (a[k] element appears only once in a[0..k]).
///       In both cases we can copy a[idx] into a[k+1] and increment k, and be sure that a[k]
///       appears in the a[0..k+1] at most twice.
/// This algorithm may be generalized for any n (max number of occurrences of a value in 
/// given array):
/// - set k=n-1;
/// - iterate from idx=n:
///     - compare a[k-n+1] and a[idx].

struct Solution;

impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.len() <= 2 {
            return nums.len() as i32;
        }

        let mut k = 1;

        for idx in 2..nums.len() {
            if nums[k - 1] != nums[idx] {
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

        let mut nums = vec![1, 1, 1, 2, 2, 3];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(k, 5, "first example case");
        assert_eq!(
            vec![1, 1, 2, 2, 3],
            nums[..(k as usize)],
            "first example case"
        );

        let mut nums = vec![0, 0, 1, 1, 1, 1, 2, 3, 3];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(k, 7, "second example case");
        assert_eq!(
            vec![0, 0, 1, 1, 2, 3, 3],
            nums[..(k as usize)],
            "second example case"
        );

        let mut nums = vec![0, 1, 1, 1, 1, 2, 3, 3];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(k, 6, "single starting number case");
        assert_eq!(
            vec![0, 1, 1, 2, 3, 3],
            nums[..(k as usize)],
            "single starting number case"
        );
    }
}
