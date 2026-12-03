fn main() {
    let class = Solution::new(vec![1, 2, 3]);
    println!("{:?}", class.shuffle());
    println!("{:?}", class.reset());
    println!("{:?}", class.shuffle());
}

struct Solution {
    arr: Vec<i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Solution {
    fn new(nums: Vec<i32>) -> Self {
        Self { arr: nums }
    }

    fn reset(&self) -> Vec<i32> {
        self.arr.clone()
    }

    fn shuffle(&self) -> Vec<i32> {
        let n = self.arr.len();

        let mut result = self.arr.clone();
        for i in 0..n {
            let r: usize = rand::random_range(0..n);
            result.swap(r, i);
        }

        result
    }
}
