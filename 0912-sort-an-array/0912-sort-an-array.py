class Solution:
    def divide(self, nums: list[int]) -> list[int]:
        if len(nums) == 1: return nums
        l,r = 0,len(nums)-1
        mid = (l + r) // 2
        left = self.divide(nums[l:mid+1])
        right = self.divide(nums[mid+1:r+1])
        return self.merge(left,right)

    def merge(self, left: list[int], right: list[int]) -> list[int]:
        l,r = 0,0
        res = []
        while l < len(left) and r < len(right):
            if left[l] <= right[r]:
                res.append(left[l])
                l += 1
            else:
                res.append(right[r])
                r += 1
        while l < len(left):
            res.append(left[l])
            l += 1
        while r < len(right):
            res.append(right[r])
            r += 1
        return res

    def sortArray(self, nums: list[int]) -> list[int]:
        return self.divide(nums)