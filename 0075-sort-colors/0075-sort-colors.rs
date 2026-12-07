impl Solution {
    pub fn sort_colors(nums: &mut Vec<i32>) {
        let n = nums.len();
       
        let mut red = 0;
        let mut white = 0;
        let mut blue = 0;

        for num in nums.iter() {
            if *num == 0 {
                red += 1;
            } else if *num == 1 {
                white += 1;
            } else {
                blue += 1;
            }
        } 

        for i in 0..n {
            if red > 0 {
                nums[i] = 0;
                red -= 1;
            } else if white > 0 {
                nums[i] = 1;
                white -= 1;
            } else {
                nums[i] = 2;
                blue -= 1;
            }
        }
    }
}