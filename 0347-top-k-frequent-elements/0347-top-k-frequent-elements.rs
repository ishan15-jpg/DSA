use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Reverse;

impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let mut freq = HashMap::new();
        for num in nums {
            *freq.entry(num).or_insert(0) += 1;
        }
        let mut min_heap = BinaryHeap::new();
        for (&num,&count) in &freq {
            min_heap.push(Reverse((count,num)));
            if min_heap.len() > k {
                min_heap.pop();
            }
        }
        let mut res: Vec<i32> = Vec::new();
        for _ in 0..k {
            let Reverse((count,num)) = min_heap.pop().unwrap();
            res.push(num);
        }
        res
    }
}