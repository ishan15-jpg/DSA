impl Solution {
    pub fn merge(left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
        let mut l = 0;
        let mut r = 0;
        let mut res = Vec::new();
        while l < left.len() && r < right.len() {
            if left[l] <= right[r] {
                res.push(left[l]);
                l += 1;
            } else {
                res.push(right[r]);
                r += 1;
            }
        }
        while l < left.len() {
            res.push(left[l]);
            l += 1;
        }
        while r < right.len() {
            res.push(right[r]);
            r += 1;
        }
        res
    }

    pub fn divide(nums: Vec<i32>) -> Vec<i32> {
        if nums.len() <= 1 { return nums; }

        let l = 0;
        let r = nums.len()-1;
        let mid = (l + r) / 2;

        let left = Self::divide(nums[l..mid+1].to_vec());
        let right = Self::divide(nums[mid+1..r+1].to_vec());

        Self::merge(left,right)
    }

    pub fn sort_array(nums: Vec<i32>) -> Vec<i32> {
        Self::divide(nums)
    }
}