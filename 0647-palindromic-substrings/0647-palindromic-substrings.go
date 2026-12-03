func countSubstrings(s string) int {
    var n int = len(s)
    var res int = 0

    dp := make([][]bool,n)
    for i := range dp {
        dp[i] = make([]bool,n)
    } 

    for i:=n-1; i>=0; i-- {
        for j:=i; j<n; j++ {
            dp[i][j] = s[i] == s[j] && (j-i+1 <= 3 || dp[i+1][j-1]) 
            if dp[i][j] == true {
                res++
            }
        }
    }

    return res
}