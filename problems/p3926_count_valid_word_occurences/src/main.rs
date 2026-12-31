use std::collections::HashMap;

pub struct Solution {}

impl Solution {
    pub fn count_word_occurrences(chunks: Vec<String>, queries: Vec<String>) -> Vec<i32> {
        let mut count = HashMap::new();

        let mut word = String::new();
        for chunk in chunks {
            for c in chunk.chars() {
                if c == ' ' || (c == '-' && word.ends_with('-')) {
                    *count.entry(word.trim_matches('-').to_string()).or_insert(0) += 1;
                    word = String::new();
                } else {
                    word.push(c);
                }
            }
        }
        *count.entry(word.trim_matches('-').to_string()).or_insert(0) += 1;

        queries
            .into_iter()
            .map(|q| *count.get(&q).unwrap_or(&0))
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3926() {
        assert_eq!(
            Solution::count_word_occurrences(
                vec!["hello wor".to_string(), "ld hello".to_string()],
                vec!["hello".to_string(), "world".to_string(), "wor".to_string()]
            ),
            vec![2, 1, 0]
        );
        assert_eq!(
            Solution::count_word_occurrences(
                vec!["a-b a--b ".to_string(), "a-".to_string(), "b".to_string()],
                vec!["a-b".to_string(), "a".to_string(), "b".to_string()]
            ),
            vec![2, 1, 1]
        );
        assert_eq!(
            Solution::count_word_occurrences(
                vec!["-cat dog- mouse".to_string()],
                vec![
                    "cat".to_string(),
                    "dog".to_string(),
                    "mouse".to_string(),
                    "cat-dog".to_string()
                ]
            ),
            vec![1, 1, 1, 0]
        );
    }
}

fn main() {}
