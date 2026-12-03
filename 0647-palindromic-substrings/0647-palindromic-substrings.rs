impl Solution {
    pub fn count_substrings(s: String) -> i32 {
        let n: usize = s.len();

        let chars: Vec<char> = s.chars().collect();
        let mut dp: Vec<Vec<bool>> = vec![vec![false;n];n];
        let mut res: i32 = 0;

        for i in (0..n).rev() {
            for j in i..n {
                dp[i][j] = chars[i] == chars[j] && (j-i+1 <= 3 || dp[i+1][j-1]);
                if dp[i][j] { res += 1; }
            }
        }

        res
    }
}