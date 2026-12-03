use std::collections::HashMap;

/**
Given an array nums of size n, return the majority element.

The majority element is the element that appears more than ⌊n / 2⌋ times. You may assume that the majority element always exists in the array.



Example 1:

Input:
let nums: Vec<i32> = vec![3, 2, 3];

Output: 3
Example 2:

Input:
let nums: Vec<i32> = vec![2, 2, 1, 1, 1, 2, 2];

Output: 2


Constraints:

n == nums.length
1 <= n <= 5 * 104
-109 <= nums[i] <= 109
The input is generated such that a majority element will exist in the array.


Follow-up: Could you solve the problem in linear time and in O(1) space?
 */
fn main() {
    let nums: Vec<i32> = vec![3, 2, 3];
    let answer = Solution::majority_element(nums);
    assert_eq!(answer, 3);

    let nums: Vec<i32> = vec![2, 2, 1, 1, 1, 2, 2];
    let answer = Solution::majority_element(nums);
    assert_eq!(answer, 2);
}

impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let half = nums.len() / 2;
        let mut map = HashMap::new();

        for num in nums {
            let v = map.entry(num).and_modify(|v| *v += 1).or_insert(1);
            if *v > half {
                return num;
            }
        }

        -1

        // let mut num_max = 0;
        // let mut rep_max = i32::MIN;
        // for (k, v) in map {
        //     if rep_max < v {
        //         num_max = k;
        //         rep_max = v;
        //     }
        // }

        // num_max
    }
}

struct Solution;
