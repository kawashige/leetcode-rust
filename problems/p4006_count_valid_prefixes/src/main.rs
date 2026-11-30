pub struct Solution {}

impl Solution {
    pub fn count_valid_prefixes(s: String) -> i32 {
        let mut count = [0_i32; 2];
        let mut result = 0;

        for i in 0..s.len() {
            count[(s.as_bytes()[i] - b'0') as usize] += 1;
            if (count[0] - count[1]).abs() < 2 {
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
    fn test_4006() {
        assert_eq!(Solution::count_valid_prefixes("00101".to_string()), 3);
        assert_eq!(Solution::count_valid_prefixes("101".to_string()), 3);
    }
}

fn main() {}
