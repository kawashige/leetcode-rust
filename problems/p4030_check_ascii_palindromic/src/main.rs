pub struct Solution {}

impl Solution {
    pub fn is_palindromic(s: String) -> bool {
        let binary_string = s
            .as_bytes()
            .iter()
            .map(|x| format!("{:08b}", x))
            .collect::<String>();
        binary_string == binary_string.chars().rev().collect::<String>()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4030() {
        assert!(Solution::is_palindromic("ff".to_string()));
        assert!(!Solution::is_palindromic("leet".to_string()));
    }
}

fn main() {}
