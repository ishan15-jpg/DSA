"""
# Definition for a Node.
class Node:
    def __init__(self, val = 0, neighbors = None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []
"""

from typing import Optional
class Solution:
    def cloneGraph(self, node: Optional['Node']) -> Optional['Node']:
        mp = {}
        def dfs(node: Optional[Node]) -> Optional[Node]:
            if node is None: 
                return None
            if node in mp:
                return mp[node]
            clone = Node(node.val)
            mp[node] = clone
            for neighbor in node.neighbors:
                clone.neighbors.append(dfs(neighbor))
            return clone
        dfs(node)
        return dfs(node)
