struct Solution;

impl Solution {
    pub fn shuffle(nums: Vec<i32>, n: i32) -> Vec<i32> {
        let mut result = Vec::with_capacity(nums.len());
        for i in 0..n as usize {
            result.push(nums[i]);
            result.push(nums[i + n as usize]);
        }
        result    
    }
}

fn main() {
    let nums = vec![2, 5, 1, 3, 4, 7];
    let n = 3;
    let result = Solution::shuffle(nums, n);
    println!("{:?}", result); // Output: [2, 3, 5, 4, 1, 7]
}

