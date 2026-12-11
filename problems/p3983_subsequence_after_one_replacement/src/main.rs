pub struct Solution {}

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        if s.len() == 1 {
            return true;
        }
        if t.len() < s.len() {
            return false;
        }

        let mut left = vec![-1; s.len()];
        let mut i = 0;
        for j in 0..t.len() {
            if s.as_bytes()[i] == t.as_bytes()[j] {
                left[i] = j as i32;
                i += 1;
                if i == s.len() {
                    break;
                }
            }
        }

        let mut right = vec![-1; s.len()];
        let mut i = s.len() - 1;
        for j in (0..t.len()).rev() {
            if s.as_bytes()[i] == t.as_bytes()[j] {
                right[i] = j as i32;
                if i == 0 {
                    break;
                }
                i -= 1;
            }
        }

        for i in 0..s.len() {
            if i == 0 {
                if 0 < right[1] {
                    return true;
                }
            } else if i == s.len() - 1 {
                if -1 < left[i - 1] && left[i - 1] < t.len() as i32 - 1 {
                    return true;
                }
            } else {
                if -1 < left[i - 1] && -1 < right[i + 1] && 1 < right[i + 1] - left[i - 1] {
                    return true;
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3983() {
        assert!(!Solution::can_make_subsequence(
            "aab".to_string(),
            "aba".to_string()
        ));
        assert!(Solution::can_make_subsequence(
            "cat".to_string(),
            "chat".to_string()
        ));
        assert!(!Solution::can_make_subsequence(
            "plane".to_string(),
            "apple".to_string()
        ));
    }
}

fn main() {}
