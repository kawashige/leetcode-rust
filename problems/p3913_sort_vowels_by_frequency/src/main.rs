pub struct Solution {}

impl Solution {
    const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

    pub fn vowels_to_index(c: char) -> usize {
        (0..Self::VOWELS.len())
            .find(|i| Self::VOWELS[*i] == c)
            .unwrap_or(std::usize::MAX)
    }

    pub fn sort_vowels(s: String) -> String {
        let mut freq = [0; 5];
        let mut first_occur = [s.len(); 5];

        let mut chars = s.chars().collect::<Vec<_>>();

        for i in 0..chars.len() {
            let j = Self::vowels_to_index(chars[i]);
            if j == std::usize::MAX {
                continue;
            }
            freq[j] += 1;
            if first_occur[j] == chars.len() {
                first_occur[j] = i;
            }
        }

        let mut vowels = (0..Self::VOWELS.len())
            .map(|i| (freq[i], first_occur[i], Self::VOWELS[i]))
            .collect::<Vec<_>>();
        vowels.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));

        for i in 0..chars.len() {
            if Self::VOWELS.contains(&chars[i]) {
                while vowels.last().unwrap().0 == 0 {
                    vowels.pop();
                }
                let j = vowels.len() - 1;
                chars[i] = vowels[j].2;
                vowels[j].0 -= 1;
            }
        }
        chars.into_iter().collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3913() {
        assert_eq!(
            Solution::sort_vowels("leetcode".to_string()),
            "leetcedo".to_string()
        );
        assert_eq!(
            Solution::sort_vowels("aeiaaioooa".to_string()),
            "aaaaoooiie".to_string()
        );
        assert_eq!(
            Solution::sort_vowels("baeiou".to_string()),
            "baeiou".to_string()
        );
    }
}

fn main() {}
