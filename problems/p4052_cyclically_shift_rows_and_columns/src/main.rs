pub struct Solution {}

impl Solution {
    pub fn cyclic_shift(
        n: i32,
        grid: Vec<Vec<i32>>,
        row_shift: Vec<i32>,
        col_shift: Vec<i32>,
    ) -> Vec<Vec<i32>> {
        let n = n as usize;
        let mut new_grid = grid.clone();
        for i in 0..row_shift.len() {
            for j in 0..n {
                new_grid[i][j] = grid[i][(j + row_shift[i] as usize) % n];
            }
        }
        let mut new_grid2 = grid.clone();
        for i in 0..col_shift.len() {
            for j in 0..n {
                new_grid2[j][i] = new_grid[(j + col_shift[i] as usize) % n][i];
            }
        }

        new_grid2
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4052() {
        assert_eq!(
            Solution::cyclic_shift(2, vec![vec![1, 2], vec![3, 4]], vec![1, 0], vec![0, 1]),
            vec![vec![2, 4], vec![3, 1]]
        );
        assert_eq!(
            Solution::cyclic_shift(
                3,
                vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]],
                vec![1, 2, 0],
                vec![2, 2, 1]
            ),
            vec![vec![7, 8, 5], vec![2, 3, 9], vec![6, 4, 1]]
        );
    }
}

fn main() {}
