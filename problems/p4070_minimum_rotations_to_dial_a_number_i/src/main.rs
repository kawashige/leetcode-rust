pub struct Solution {}

impl Solution {
    pub fn min_rotations(s: String) -> i32 {
        let mut cur = 0;
        let mut result = 0;

        for b in s.as_bytes() {
            let d = (b - b'0') as i32;
            result += (d - cur).abs().min(d.min(cur) + 9 - d.max(cur) + 1);
            cur = d;
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4070() {
        assert_eq!(Solution::min_rotations("0192837465".to_string()), 25);
        assert_eq!(Solution::min_rotations("1200210200".to_string()), 12);
    }
}

fn main() {}
