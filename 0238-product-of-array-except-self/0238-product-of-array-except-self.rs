impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut pre: Vec<i32> = vec![1;nums.len()];
        let mut suff: Vec<i32> = vec![1;nums.len()];
        for i in 1..nums.len() {
            pre[i] = pre[i-1] * nums[i-1];
            suff[nums.len()-i-1] = suff[nums.len()-i] * nums[nums.len()-i];
        }
        let mut res: Vec<i32> = Vec::new();
        for i in 0..nums.len() {
            res.push(pre[i] * suff[i]);
        }
        res
    }
}