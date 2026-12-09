pub struct Solution {}

impl Solution {
    pub fn c_to_i(c: char) -> usize {
        if c.is_ascii_digit() {
            (c as u8 - b'0') as usize
        } else if c.is_ascii_lowercase() {
            (c as u8 - b'a') as usize + 10
        } else {
            (c as u8 - b'A') as usize + 36
        }
    }
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut can_replace = [[false; 62]; 62];
        for i in 0..can_replace.len() {
            can_replace[i][i] = true;
        }
        for m in mappings {
            can_replace[Self::c_to_i(m[0])][Self::c_to_i(m[1])] = true;
        }

        let s_chars = s.chars().collect::<Vec<_>>();
        let sub_chars = sub.chars().collect::<Vec<_>>();

        for i in 0..s_chars.len() {
            if s_chars.len() < i + sub_chars.len() {
                break;
            }
            let mut found = true;
            for j in 0..sub_chars.len() {
                if !can_replace[Self::c_to_i(sub_chars[j])][Self::c_to_i(s_chars[i + j])] {
                    found = false;
                    break;
                }
            }
            if found {
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_2301() {
        assert!(Solution::match_replacement(
            "fool3e7bar".to_string(),
            "leet".to_string(),
            vec![vec!['e', '3'], vec!['t', '7'], vec!['t', '8']]
        ));
        assert!(!Solution::match_replacement(
            "fooleetbar".to_string(),
            "f00l".to_string(),
            vec![vec!['o', '0']]
        ));
        assert!(Solution::match_replacement(
            "Fool33tbaR".to_string(),
            "leetd".to_string(),
            vec![
                vec!['e', '3'],
                vec!['t', '7'],
                vec!['t', '8'],
                vec!['d', 'b'],
                vec!['p', 'b']
            ]
        ));
    }
}

fn main() {}
