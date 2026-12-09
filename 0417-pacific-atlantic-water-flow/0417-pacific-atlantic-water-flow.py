class Solution:
    def pacificAtlantic(self, heights: list[list[int]]) -> list[list[int]]:
        ROWS,COLS = len(heights),len(heights[0])
        directions = ((1,0),(0,-1),(-1,0),(0,1))
        pac = set()
        atl = set()
        def dfs(r: int, c: int, visit: set[list[int]], prev_val: int):
            if r < 0 or c < 0 or r >= ROWS or c >= COLS or heights[r][c] < prev_val: return
            visit.add((r,c))
            for dx,dy in directions:
                if (r+dx,c+dy) not in visit:
                    dfs(r+dx,c+dy,visit,heights[r][c])

        for r in range(ROWS):
            dfs(r,0,pac,heights[r][0])
            dfs(r,COLS-1,atl,heights[r][COLS-1])
        for c in range(COLS):
            dfs(0,c,pac,heights[0][c])
            dfs(ROWS-1,c,atl,heights[ROWS-1][c])
        res = []
        for r in range(ROWS):
            for c in range(COLS):
                if (r,c) in pac and (r,c) in atl:
                    res.append([r,c])
        return res