pub struct Solution {}

impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        let mut result = 0;

        let mut dp = vec![vec![0; grid[0].len()]; grid.len()];
        for i in (0..grid.len()).rev() {
            for j in 0..grid[0].len() {
                if grid[i][j] == 0 {
                    continue;
                }
                dp[i][j] = 1;
                if j == 0 || j == grid[0].len() - 1 || i == grid.len() - 1 {
                    continue;
                }
                if grid[i + 1][j] == 1 {
                    dp[i][j] = dp[i + 1][j - 1].min(dp[i + 1][j + 1]) + 1;
                }
                result += dp[i][j] - 1;
            }
        }

        let mut dp = vec![vec![0; grid[0].len()]; grid.len()];
        for i in 0..grid.len() {
            for j in 0..grid[0].len() {
                if grid[i][j] == 0 {
                    continue;
                }
                dp[i][j] = 1;
                if j == 0 || j == grid[0].len() - 1 || i == 0 {
                    continue;
                }
                if grid[i - 1][j] == 1 {
                    dp[i][j] = dp[i - 1][j - 1].min(dp[i - 1][j + 1]) + 1;
                }
                result += dp[i][j] - 1;
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_2089() {
        assert_eq!(
            Solution::count_pyramids(vec![vec![0, 1, 1, 0], vec![1, 1, 1, 1]]),
            2
        );
        assert_eq!(
            Solution::count_pyramids(vec![vec![1, 1, 1], vec![1, 1, 1]]),
            2
        );
        assert_eq!(
            Solution::count_pyramids(vec![
                vec![1, 1, 1, 1, 0],
                vec![1, 1, 1, 1, 1],
                vec![1, 1, 1, 1, 1],
                vec![0, 1, 0, 0, 1]
            ]),
            13
        );
    }
}

fn main() {}
