# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right
class Solution:
    def postorderTraversal(self, root: TreeNode | None) -> list[int]:
        res = []
        while root:
            if root.right:
                curr = root.right
                while curr.left and curr.left != root:
                    curr = curr.left
                if curr.left:
                    curr.left = None
                    root = root.left
                else:
                    curr.left = root
                    res.append(root.val)
                    root = root.right
            else:
                res.append(root.val)
                root = root.left
        res.reverse()
        return res