pub struct Solution {}

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last_index = [-1; 26];
        let mut result = 0;

        for i in 0..s.len() {
            let j = (s.as_bytes()[i] - b'a') as usize;
            last_index[j] = i as i64;
            for k in 0..last_index.len() {
                if last_index[k] != -1 {
                    result += last_index[k] + 1;
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_2262() {
        assert_eq!(Solution::appeal_sum("abbca".to_string()), 28);
        assert_eq!(Solution::appeal_sum("code".to_string()), 20);
    }
}

fn main() {}
