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


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Trie {
    fn new() -> Self {
        Trie {
            root: TrieNode::new()
        }
    }
    
    fn insert(&mut self, word: String) {
        fn util(word: &[u8], root: &mut TrieNode) {
            if word.is_empty() {
                root.is_terminal = true;
                return;
            }
            let idx: u8 = word[0] - b'a';
            let child: &mut TrieNode = root.children.entry(idx).or_insert_with(TrieNode::new);
            util(&word[1..], child);
        }
        util(word.as_bytes(), &mut self.root);
    }
    
    fn search(&self, word: String) -> bool {
        fn search_util(word: &[u8], root: &TrieNode) -> bool {
            if word.is_empty() {
                return root.is_terminal == true;
            }
            let idx: u8 = word[0] - b'a';
            if root.children.get(&idx).is_none() {
                return false;
            }
            search_util(&word[1..], &root.children.get(&idx).unwrap())
        }
        search_util(word.as_bytes(), &self.root)
    }
    
    fn starts_with(&self, prefix: String) -> bool {
        fn util(prefix: &[u8], root: &TrieNode) -> bool {
            if prefix.is_empty() {
                return true;
            }
            let idx: u8 = prefix[0] - b'a';
            if root.children.get(&idx).is_none() {
                return false;
            }
            util(&prefix[1..], &root.children.get(&idx).unwrap())
        }
        util(prefix.as_bytes(), &self.root)
    }
}

/**
 * Your Trie object will be instantiated and called as such:
 * let obj = Trie::new();
 * obj.insert(word);
 * let ret_2: bool = obj.search(word);
 * let ret_3: bool = obj.starts_with(prefix);
 */