use std::collections::VecDeque;

struct MyStack {
    primary: VecDeque<i32>
}


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl MyStack {
    fn new() -> Self {
        Self{ primary: VecDeque::new() }
    }
    
    fn push(&mut self, x: i32) {
        self.primary.push_back(x);
    }
    
    fn pop(&mut self) -> i32 {
        for _ in 0..self.primary.len()-1 {
            if let Some(item) = self.primary.pop_front() {
                self.primary.push_back(item);
            }
        }
        let res: i32 = self.primary.pop_front().unwrap();
        res
    }
    
    fn top(&mut self) -> i32 {
        let res = self.pop();
        self.primary.push_back(res);
        res
    }
    
    fn empty(&self) -> bool {
        self.primary.len() == 0
    }
}

/**
 * Your MyStack object will be instantiated and called as such:
 * let obj = MyStack::new();
 * obj.push(x);
 * let ret_2: i32 = obj.pop();
 * let ret_3: i32 = obj.top();
 * let ret_4: bool = obj.empty();
 */