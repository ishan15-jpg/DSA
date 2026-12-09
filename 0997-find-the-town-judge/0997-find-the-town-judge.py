class Solution:
    def findJudge(self, n: int, trust: list[list[int]]) -> int:
        trust_count = { i:0 for i in range(1,n+1) }
        trust_someone = set()
        for t in trust:
            trust_count[t[1]] += 1
            trust_someone.add(t[0])
        for i in range(1,n+1):
            if i not in trust_someone and trust_count[i] == n-1:
                return i
        return -1