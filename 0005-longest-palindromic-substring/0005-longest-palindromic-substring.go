func longestPalindrome(s string) string {
    var n int32 = int32(len(s))

    var resLen int32 = 1
    var resIdx int32 = 0
    
    for i := range(n) {
        var l int32 = i
        var r int32 = i
        for l >= 0 && r < n && s[l] == s[r] {
            if r-l+1 > resLen {
                resLen = r-l+1
                resIdx = l
            }
            l--
            r++
        }

        l = i
        r = i+1
        for l >= 0 && r < n && s[l] == s[r] {
            if r-l+1 > resLen {
                resLen = r-l+1
                resIdx = l
            }
            l--
            r++
        } 
    }

    return s[resIdx:resIdx+resLen]
}