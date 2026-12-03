impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let n: usize = s.len();
        let chars: Vec<char> = s.chars().collect();


        let mut dp: Vec<Vec<bool>> = vec![vec![false;s.len()];s.len()];
        let mut max_len: usize = 1;
        let mut res: String = chars[s.len()-1].to_string();

        for i in (0..n).rev() {
            for j in i..n {
                dp[i][j] = chars[i] == chars[j] && (j-i+1 <= 3 || dp[i+1][j-1]);
                if dp[i][j] && j-i+1 > max_len {
                    max_len = j-i+1;
                    res = (&s[i..j+1]).to_string();
                }
            }
        }
        
        res
    }
}