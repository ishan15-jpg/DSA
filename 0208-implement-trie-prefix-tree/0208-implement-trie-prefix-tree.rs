use std::collections::HashMap;

struct TrieNode {
    children: HashMap<u8,TrieNode>,
    is_terminal: bool
}

impl TrieNode {
    fn new() -> Self {
        TrieNode {
            children: HashMap::new(),
            is_terminal: false
        }
    }
}

struct Trie {
    root: TrieNode
}

impl Trie {

    fn new() -> Self {
        Trie{
            root: TrieNode::new()
        }
    }
    
    fn insert(&mut self, word: String) {
        fn util(root: &mut TrieNode, word: &[u8]){
            if word.is_empty() {
                root.is_terminal = true;
                return;
            }
            let idx: u8 = word[0] - b'a';
            let child: &mut TrieNode = root.children.entry(idx).or_insert_with(TrieNode::new);
            util(child, &word[1..]);
        }
        util(&mut self.root, word.as_bytes());
    }
    
    fn search(&self, word: String) -> bool {
        fn util(root: &TrieNode, word: &[u8]) -> bool {
            if word.is_empty() {
                return root.is_terminal;
            }
            let idx: u8 = word[0] - b'a';
            if root.children.get(&idx).is_none() {
                return false;
            }
            util(&root.children.get(&idx).unwrap(), &word[1..])
        }
        util(&self.root, word.as_bytes())
    }
    
    fn starts_with(&self, prefix: String) -> bool {
        fn util(root: &TrieNode, prefix: &[u8]) -> bool {
            if prefix.is_empty() {
                return true;
            }
            let idx: u8 = prefix[0] - b'a';
            if root.children.get(&idx).is_none() {
                return false;
            }
            util(&root.children.get(&idx).unwrap(), &prefix[1..])
        }
        util(&self.root, prefix.as_bytes())
    }
}

/**
 * Your Trie object will be instantiated and called as such:
 * let obj = Trie::new();
 * obj.insert(word);
 * let ret_2: bool = obj.search(word);
 * let ret_3: bool = obj.starts_with(prefix);
 */