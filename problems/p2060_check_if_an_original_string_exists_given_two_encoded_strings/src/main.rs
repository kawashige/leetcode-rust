pub struct Solution {}

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let s1: Vec<char> = s1.chars().collect();
        let s2: Vec<char> = s2.chars().collect();
        let m = s1.len();
        let n = s2.len();
        let mut f = vec![vec![vec![vec![-1; 1000]; 2]; n + 1]; m + 1];

        fn is_letter(c: char) -> bool {
            c >= 'a' && c <= 'z'
        }

        fn is_digit(c: char) -> bool {
            c >= '0' && c <= '9'
        }

        fn dfs(
            i: usize,
            j: usize,
            which: usize,
            rest: usize,
            s1: &Vec<char>,
            s2: &Vec<char>,
            f: &mut Vec<Vec<Vec<Vec<i32>>>>,
        ) -> bool {
            let m = s1.len();
            let n = s2.len();

            if f[i][j][which][rest] != -1 {
                return f[i][j][which][rest] == 1;
            }

            let mut result = false;

            if which == 0 {
                if j == n {
                    result = i == m && rest == 0;
                } else if is_letter(s2[j]) {
                    if rest == 0 && i != m && is_letter(s1[i]) {
                        result = if s1[i] == s2[j] {
                            dfs(i + 1, j + 1, 0, 0, s1, s2, f)
                        } else {
                            false
                        };
                    } else {
                        result = if rest >= 1 {
                            dfs(i, j + 1, 0, rest - 1, s1, s2, f)
                        } else {
                            dfs(i, j + 1, 1, 1, s1, s2, f)
                        };
                    }
                } else {
                    let mut x = 0;
                    let mut k = j;
                    while k < n && is_digit(s2[k]) {
                        x = x * 10 + (s2[k] as usize - '0' as usize);
                        if (rest >= x && dfs(i, k + 1, 0, rest - x, s1, s2, f))
                            || (rest < x && dfs(i, k + 1, 1, x - rest, s1, s2, f))
                        {
                            result = true;
                            break;
                        }
                        k += 1;
                    }
                }
            } else {
                if i == m {
                    result = j == n && rest == 0;
                } else if is_letter(s1[i]) {
                    if rest == 0 && j != n && is_letter(s2[j]) {
                        result = if s1[i] == s2[j] {
                            dfs(i + 1, j + 1, 0, 0, s1, s2, f)
                        } else {
                            false
                        };
                    } else {
                        result = if rest >= 1 {
                            dfs(i + 1, j, 1, rest - 1, s1, s2, f)
                        } else {
                            dfs(i + 1, j, 0, 1, s1, s2, f)
                        };
                    }
                } else {
                    let mut x = 0;
                    let mut k = i;
                    while k < m && is_digit(s1[k]) {
                        x = x * 10 + (s1[k] as usize - '0' as usize);
                        if (rest >= x && dfs(k + 1, j, 1, rest - x, s1, s2, f))
                            || (rest < x && dfs(k + 1, j, 0, x - rest, s1, s2, f))
                        {
                            result = true;
                            break;
                        }
                        k += 1;
                    }
                }
            }

            f[i][j][which][rest] = if result { 1 } else { 0 };
            result
        }

        dfs(0, 0, 0, 0, &s1, &s2, &mut f)
    }
}
#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_2060() {
        assert!(Solution::possibly_equals(
            "internationalization".to_string(),
            "i18n".to_string()
        ));
        assert!(Solution::possibly_equals(
            "l123e".to_string(),
            "44".to_string()
        ));
        assert!(!Solution::possibly_equals(
            "a5b".to_string(),
            "c5b".to_string()
        ));
    }
}

fn main() {}
