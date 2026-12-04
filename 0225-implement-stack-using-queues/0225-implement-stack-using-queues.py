class MyStack:
    def __init__(self):
        self.__primary: list[int] = []

    def push(self, x: int) -> None:
        self.__primary.append(x)

    def pop(self) -> int:
        i = 0
        while self.__primary and i != len(self.__primary)-1:
            self.__primary.append(self.__primary.pop(0))
            i += 1
        res = self.__primary.pop(0)
        i = 0
        return res 

    def top(self) -> int:
        res: int = self.pop()
        self.__primary.append(res)
        return res

    def empty(self) -> bool:
        return len(self.__primary) == 0

# Your MyStack object will be instantiated and called as such:
# obj = MyStack()
# obj.push(x)
# param_2 = obj.pop()
# param_3 = obj.top()
# param_4 = obj.empty()