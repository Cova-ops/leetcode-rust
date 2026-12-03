/**
Given a positive integer n, write a function that returns the number of set bits in its binary representation (also known as the Hamming weight).



Example 1:

Input:
let n: i32 = 11;


Output: 3

Explanation:

The input binary string 1011 has a total of three set bits.

Example 2:

Input:
let n: i32 = 128;


Output: 1

Explanation:

The input binary string 10000000 has a total of one set bit.

Example 3:

Input:
let n: i32 = 2147483645;


Output: 30

Explanation:

The input binary string 1111111111111111111111111111101 has a total of thirty set bits.



Constraints:

1 <= n <= 231 - 1


Follow up: If this function is called many times, how would you optimize it?
 */
fn main() {
    let n: i32 = 11;
    let answer = Solution::hamming_weight(n);
    assert_eq!(answer, 3);

    let n: i32 = 128;
    let answer = Solution::hamming_weight(n);
    assert_eq!(answer, 1);

    let n: i32 = 2147483645;
    let answer = Solution::hamming_weight(n);
    assert_eq!(answer, 30);
}

struct Solution;
impl Solution {
    pub fn hamming_weight(mut n: i32) -> i32 {
        let mut result = 0;
        while n > 0 {
            result += n & 1;
            n = n >> 1;
        }

        result
    }
}
