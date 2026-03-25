struct Solution;

impl Solution {
    pub fn get_concatenation(nums: Vec<i32>) -> Vec<i32> {
        let mut result = Vec::with_capacity(nums.len() * 2);
        result.extend(&nums);
        result.extend(&nums);
        result
    }
}

fn main() {
    let nums = vec![1, 2, 1];
    let result = Solution::get_concatenation(nums);
    println!("{:?}", result); // Output: [1, 2, 1, 1, 2, 1]
}