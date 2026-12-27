pub struct Solution {}

impl Solution {
    pub fn min_flips(s: String) -> i32 {
        let mut count = [0; 2];
        for i in 0..s.len() {
            count[(s.as_bytes()[i] - b'0') as usize] += 1;
        }
        if count[0] == 1
            || count[1] < 2
            || (count[1] == 2 && s.as_bytes()[0] == b'1' && s.as_bytes()[s.len() - 1] == b'1')
        {
            return 0;
        }

        count[0].min(
            count[1]
                - if s.as_bytes()[0] == b'1' && s.as_bytes()[s.len() - 1] == b'1' {
                    2
                } else {
                    1
                },
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3922() {
        assert_eq!(Solution::min_flips("1010".to_string()), 1);
        assert_eq!(Solution::min_flips("0110".to_string()), 1);
        assert_eq!(Solution::min_flips("1000".to_string()), 0);
    }
}

fn main() {}
