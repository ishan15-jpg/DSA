class Solution:
    def rec(self, i: int, s: str, wordDict: list[str]) -> bool:
        if i >= len(s): return True
        for j in range(i,len(s)):
            if s[i:j+1] in wordDict and self.rec(j+1,s,wordDict): 
                return True
        return False

    def memo(self, i: int, s: str, wordDict: list[str], dp: list[int]) -> bool:
        if i >= len(s): return True
        if dp[i] != -1: return dp[i] == 1
        can_break = False
        for j in range(i,len(s)):
            if s[i:j+1] in wordDict and self.memo(j+1,s,wordDict,dp):
                can_break = True
        dp[i] = 1 if can_break else 0
        return dp[i] == 1

    def tab(self, s: str, wordDict: list[str]) -> bool:
        dp = [False] * (len(s) + 1)
        dp[len(s)] = True
        for i in range(len(s)-1,-1,-1):
            can_break = False
            for j in range(i,len(s)):
                if s[i:j+1] in wordDict and dp[j+1]:
                    can_break = True
            dp[i] = can_break
        return dp[0]

    def wordBreak(self, s: str, wordDict: list[str]) -> bool:
        # dp = [-1] * len(s)
        return self.tab(s,wordDict)