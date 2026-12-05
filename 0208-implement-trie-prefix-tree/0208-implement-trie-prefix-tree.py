class TrieNode:
    def __init__(self):
        self.children: dict[int,TrieNode] = { c:None for c in range(26) }
        self.is_terminal = False

class Trie:
    def __init__(self):
        self.root = TrieNode()

    def insert(self, word: str) -> None:
        def insert_util(word: str, root: TrieNode) -> None:
            if not word: 
                root.is_terminal = True
                return
            idx = ord(word[0]) - ord('a')
            if not root.children[idx]:
                root.children[idx] = TrieNode()
            insert_util(word[1:], root.children[idx])
        insert_util(word, self.root)

    def search(self, word: str) -> bool:
        def search_util(word: str, root: TrieNode) -> bool:
            if not word: return root.is_terminal
            idx = ord(word[0]) - ord('a')
            if not root.children[idx]:
                return False
            return search_util(word[1:], root.children[idx])
        return search_util(word, self.root)

    def startsWith(self, prefix: str) -> bool:
        def util(prefix: str, root: TrieNode) -> bool:
            if not prefix: return True
            idx = ord(prefix[0]) - ord('a')
            if not root.children[idx]:
                return False
            return util(prefix[1:], root.children[idx])
        return util(prefix, self.root)


# Your Trie object will be instantiated and called as such:
# obj = Trie()
# obj.insert(word)
# param_2 = obj.search(word)
# param_3 = obj.startsWith(prefix)