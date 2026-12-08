pub struct Solution {}

impl Solution {
    pub fn count_rotations(s: String, k: i32) -> i32 {
        let k = k as usize;
        let mut result = 0;

        for i in 0..s.len() {
            let mut score = 0;

            for j in 0..s.len() - 1 {
                if s.as_bytes()[(i + j) % s.len()] == s.as_bytes()[(i + j + 1) % s.len()] {
                    score += 1;
                }
            }
            if score == k {
                result += 1;
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4043() {
        assert_eq!(Solution::count_rotations("aab".to_string(), 1), 2);
        assert_eq!(Solution::count_rotations("abca".to_string(), 0), 1);
    }
}

fn main() {}
