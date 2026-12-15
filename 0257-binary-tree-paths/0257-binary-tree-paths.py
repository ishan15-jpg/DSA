# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right
class Solution:
    def binaryTreePaths(self, root: TreeNode | None) -> list[str]:
        paths = []
        def dfs(root: TreeNode | None, path: list[int]):
            if not root: return
            if not root.left and not root.right:
                path.append(root.val)
                paths.append(path[:])
                path.pop()
                return
            path.append(root.val)
            dfs(root.left, path)
            dfs(root.right, path)
            path.pop()
        dfs(root, [])
        res = []
        for path in paths:
            res.append("->".join(str(p) for p in path))
        return res