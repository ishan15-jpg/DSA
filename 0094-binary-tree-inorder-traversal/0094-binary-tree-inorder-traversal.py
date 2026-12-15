# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right
class Solution:
    def inorderTraversal(self, root: TreeNode | None) -> list[int]:
        res = []
        while root:
            if root.left:
                curr = root.left
                while curr.right and curr.right != root:
                    curr = curr.right
                if curr.right:
                    curr.right = None
                    res.append(root.val)
                    root = root.right
                else:
                    curr.right = root
                    root = root.left
            else:
                res.append(root.val)
                root = root.right
        return res