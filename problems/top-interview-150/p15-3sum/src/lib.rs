mod solution_1 {
    #![allow(unused)]

    /// Problem: https://leetcode.com/problems/3sum/description
    ///
    /// Time complexity: O(n^2)
    /// Space complexity: O(1)
    ///
    /// Approach:
    /// - Sort the array;
    /// - Let fixed point be numbers in nums[0..-2]; iterate over fixed points:
    ///     - Interpret nums[fixed_point_idx+1..] as an array for which we want to solve 2-sum problem,
    ///       having the sum value set to -fixed_point value.

    struct Solution;

    use std::cmp::Ordering;
    use std::collections::{HashMap, HashSet};

    impl Solution {
        pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
            if nums.len() < 2 {
                return vec![];
            }

            nums.sort();
            let mut solutions: HashSet<Vec<i32>> = HashSet::new();

            for fixed_point_idx in 0..(nums.len() - 2) {
                if nums[fixed_point_idx] > 0 {
                    break;
                }
                let mut left_candidate_idx = fixed_point_idx + 1;
                let mut right_candidate_idx = nums.len() - 1;

                while left_candidate_idx < right_candidate_idx {
                    let fixed_point = nums[fixed_point_idx];
                    let left_candidate = nums[left_candidate_idx];
                    let right_candidate = nums[right_candidate_idx];
                    match (fixed_point + left_candidate + right_candidate).cmp(&0) {
                        Ordering::Equal => {
                            solutions.insert(vec![fixed_point, left_candidate, right_candidate]);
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
                        Ordering::Greater if (fixed_point + left_candidate) > 0 => break,
                        Ordering::Greater => right_candidate_idx -= 1,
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
            let nums = vec![];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, Vec::<Vec<i32>>::new());

            let nums = vec![1];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, Vec::<Vec<i32>>::new());

            let nums = vec![1, 2];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, Vec::<Vec<i32>>::new());

            let nums = vec![-1, 0, 1, 2, -1, -4];
            let solution = Solution::three_sum(nums);
            assert!(solution.contains(&vec![-1, -1, 2]));
            assert!(solution.contains(&vec![-1, 0, 1]));

            let nums = vec![0, 1, 1];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, Vec::<Vec<i32>>::new());

            let nums = vec![0, 0, 0];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, vec![vec![0, 0, 0]]);
        }
    }
}

mod solution_2 {
    #![allow(unused)]
    struct Solution;

    use std::cmp::Ordering;
    use std::collections::{HashMap, HashSet};

    impl Solution {
        pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
            if nums.len() < 3 {
                return vec![];
            }

            // branchless min/max
            let mut min = nums[0];
            let mut max = nums[0];
            for &v in &nums {
                {
                    // mask is all-ones if min < v, all-zeroes otherwise
                    let mask = -((min > v) as i32);
                    // maybe_xor is (min xor v) if min < v, all-zeroes otherwise
                    let maybe_xor = (min ^ v) & mask;
                    // min set to (min xor v xor min = v) if min < v, (min xor 0 = min) otherwise
                    min = min ^ maybe_xor;
                }
                {
                    let mask = -((max < v) as i32);
                    let maybe_xor = (max ^ v) & mask;
                    max = max ^ maybe_xor;
                }
            }
            if min > 0 || max < 0 {
                // no zero-sum possible
                return vec![];
            }

            // clamp min and max
            if min < -max * 2 {
                min = -max * 2 // no possible solution for min + any_x + any_y = 0
            }
            if max > -min * 2 {
                max = -min * 2 // no possible solution for max + any_x + any_y = 0
            }

            // build frequency table (capped at 3)
            let range = (max - min + 1) as usize;
            let mut frequences = vec![0u8; range];
            for &v in &nums {
                let idx = v.wrapping_sub(min) as usize;
                if idx < range {
                    unsafe {
                        let v_freq = frequences.get_unchecked_mut(idx);
                        *v_freq += (*v_freq < 3) as u8;
                    }
                }
            }

            // build the list of unique elements
            let mut uniq = Vec::with_capacity(nums.len());
            unsafe {
                for v in min..=max {
                    let idx = (v - min) as usize;
                    if *frequences.get_unchecked(idx) != 0 {
                        uniq.push(v);
                    }
                }
            }

            // build the resulting vector, capped at uniq.len()
            let mut results = Vec::with_capacity(uniq.len());

            // triple zero
            let zero_idx = (-min) as usize;
            let triple_zero = frequences[zero_idx] >= 3;
            frequences[zero_idx] = (frequences[zero_idx] > 0) as u8;
            if triple_zero {
                results.push(vec![0, 0, 0]);
            }
            if uniq.len() < 2 {
                return results;
            }

            // (a,b,b)
            // a + 2b = 0
            // b = -a/2 (a must be even)
            for &a in &uniq {
                let b = -a / 2;
                let b_idx = (b - min) as usize;
                if (a & 1) == 0 && frequences[b_idx] >= 2 {
                    results.push(vec![a, b, b]);
                }
            }
            if uniq.len() < 3 {
                return results;
            }

            // partitioning
            let min_v = uniq[0];
            let max_v = uniq[uniq.len() - 1];
            let uniq_slice = &uniq[..];

            // partition of values min..0
            let p_zero = uniq_slice.partition_point(|&x| x <= 0);
            // partition of values min..-max/2
            let p_mid = uniq_slice.partition_point(|&x| x < (-max_v / 2));
            // partition of values min..-min/2
            let mut j_min = uniq_slice.partition_point(|&x| x < (-min_v / 2));
            let mut j_max = j_min;

            // (a < c < b) region
            unsafe {
                for i in 0..p_mid {
                    let a = *uniq_slice.get_unchecked(i);
                    let bound = (-a + 2) >> 1;

                    // while (u[jMin - 1] >= bound) jMin--;
                    while j_min > 0 && *uniq_slice.get_unchecked(j_min - 1) >= bound {
                        j_min -= 1;
                    }

                    // for j=jMin..m
                    for j in j_min..uniq.len() {
                        let b = *uniq_slice.get_unchecked(j);
                        let c = -a - b;
                        if *frequences.get_unchecked((c - min) as usize) != 0 {
                            results.push(vec![a, b, c]);
                        }
                    }
                }
            }

            // (a < b < c) region
            unsafe {
                for i in p_mid..p_zero {
                    let a = *uniq_slice.get_unchecked(i);
                    let bound = (-a + 1) >> 1;

                    // while (u[jMax - 1] >= bound) jMax--;
                    while j_max > 0 && *uniq_slice.get_unchecked(j_max - 1) >= bound {
                        j_max -= 1;
                    }

                    for j in (i + 1)..j_max {
                        let b = *uniq_slice.get_unchecked(j);
                        let c = -a - b;
                        if *frequences.get_unchecked((c - min) as usize) != 0 {
                            results.push(vec![a, b, c]);
                        }
                    }
                }
            }

            results
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test() {
            // let nums = vec![];
            // let solution = Solution::three_sum(nums);
            // assert_eq!(solution, Vec::<Vec<i32>>::new());

            // let nums = vec![1];
            // let solution = Solution::three_sum(nums);
            // assert_eq!(solution, Vec::<Vec<i32>>::new());

            // let nums = vec![1, 2];
            // let solution = Solution::three_sum(nums);
            // assert_eq!(solution, Vec::<Vec<i32>>::new());

            let nums = vec![-1, 0, 1, 2, -1, -4];
            let solution = Solution::three_sum(nums);
            assert!(solution.contains(&vec![-1, -1, 2]));
            assert!(solution.contains(&vec![-1, 0, 1]));

            let nums = vec![0, 1, 1];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, Vec::<Vec<i32>>::new());

            let nums = vec![0, 0, 0];
            let solution = Solution::three_sum(nums);
            assert_eq!(solution, vec![vec![0, 0, 0]]);
        }
    }
}
