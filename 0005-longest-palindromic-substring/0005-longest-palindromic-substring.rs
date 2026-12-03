impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let n: usize = s.len();

        let mut res_idx: i32 = 0;
        let mut max_len: i32 = 1;

        let chars: Vec<char> = s.chars().collect();

        for i in 0..n {
            let mut l: i32 = i.try_into().unwrap();
            let mut r: i32 = i.try_into().unwrap();
            while l >= 0 && r < n.try_into().unwrap() && chars[l as usize] == chars[r as usize] {
                let curr_len: i32 = r-l+1;
                if curr_len > max_len {
                    max_len = r-l+1;
                    res_idx = l;
                }
                l -= 1;
                r += 1;
            }
            l = i.try_into().unwrap();
            r = (i+1).try_into().unwrap();
            while l >= 0 && r < n.try_into().unwrap() && chars[l as usize] == chars[r as usize] {
                let curr_len: i32 = r-l+1;
                if curr_len > max_len {
                    max_len = r-l+1;
                    res_idx = l;
                }
                l -= 1;
                r += 1;
            }
        }

        (&s[(res_idx as usize)..((res_idx+max_len) as usize)]).to_string()
    }
}