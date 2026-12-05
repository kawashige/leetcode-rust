use std::collections::HashMap;

pub struct Solution {}

impl Solution {
    pub fn longest_balanced(s: String) -> i32 {
        let mut count = vec![[0; 2]; s.len()];
        let mut has_one = HashMap::new();
        let mut has_zero = HashMap::new();
        let mut all = HashMap::new();
        all.insert(0, -1);
        for i in 0..s.len() {
            if 0 < i {
                count[i][0] += count[i - 1][0];
                count[i][1] += count[i - 1][1];
            }
            count[i][(s.as_bytes()[i] - b'0') as usize] += 1;
            let p = count[i][0] - count[i][1];
            if !all.contains_key(&p) {
                all.insert(p, i as i32);
            }
            if 0 < count[i][0] && !has_zero.contains_key(&p) {
                has_zero.insert(p, i as i32);
            }
            if 0 < count[i][1] && !has_one.contains_key(&p) {
                has_one.insert(p, i as i32);
            }
        }

        let mut result = 0;

        for i in 0..s.len() {
            let p = count[i][0] - count[i][1];
            if p == 0 {
                result = i as i32 + 1;
            } else {
                // 2
                if 0 < count[count.len() - 1][1] - count[i][1] && all.contains_key(&(p - 2)) {
                    result = result.max(i as i32 - all.get(&(p - 2)).unwrap());
                } else if has_one.contains_key(&(p - 2)) {
                    result = result.max(i as i32 - has_one.get(&(p - 2)).unwrap());
                }

                // -2
                if 0 < count[count.len() - 1][0] - count[i][0] && all.contains_key(&(2 + p)) {
                    result = result.max(i as i32 - all.get(&(2 + p)).unwrap());
                } else if has_zero.contains_key(&(2 + p)) {
                    result = result.max(i as i32 - has_zero.get(&(2 + p)).unwrap());
                }
            }
        }

        result as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3900() {
        assert_eq!(Solution::longest_balanced("01111".to_string()), 2);
        assert_eq!(Solution::longest_balanced("100001".to_string()), 4);
        assert_eq!(Solution::longest_balanced("111".to_string()), 0);
    }
}

fn main() {}
