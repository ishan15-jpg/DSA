class Solution:
    def islandPerimeter(self, grid: list[list[int]]) -> int:
        visited = [[False] * len(grid[0]) for _ in range(len(grid))]
        directions = ((1,0),(0,-1),(-1,0),(0,1))
        def dfs(r: int, c: int, visited: list[list[int]], grid: list[list[int]]) -> int:
            if r < 0 or c < 0 or r >= len(grid) or c >= len(grid[0]) or grid[r][c] != 1:
                return 1
            if visited[r][c]:
                return 0
            visited[r][c] = True
            perimeter = 0
            for d in directions:
                nr,nc = r+d[0],c+d[1]
                perimeter += dfs(nr,nc,visited,grid)
            return perimeter
        perimeter = 0
        for r in range(len(grid)):
            for c in range(len(grid[0])):
                if grid[r][c] == 1 and not visited[r][c]:
                    perimeter += dfs(r,c,visited,grid)
        return perimeter