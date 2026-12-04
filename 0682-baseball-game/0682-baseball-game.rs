impl Solution {
    pub fn cal_points(operations: Vec<String>) -> i32 {
        let mut scores: Vec<i32> = Vec::new();
        for op in operations {
            match op.as_str() {
                "C" => {
                    scores.pop();
                },
                "D" => {
                    if let Some(prev_score) = scores.get(scores.len()-1) {
                        scores.push(prev_score * 2);
                    }
                },
                "+" => {
                    let mut score = 0;
                    if let Some(prev_score) = scores.get(scores.len()-1) {
                        score += prev_score;
                    }
                    if let Some(prev_prev_score) = scores.get(scores.len()-2) {
                        score += prev_prev_score;
                    }
                    scores.push(score);
                },
                _ => {
                    let score: i32 = op.parse().unwrap();
                    scores.push(score);
                }
            }
        }
        let mut res: i32 = 0;
        for score in scores {
            res += score;
        }
        res
    }
}