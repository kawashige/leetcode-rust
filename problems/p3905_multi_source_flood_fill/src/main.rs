use std::{cmp::Reverse, collections::BinaryHeap};

pub struct Solution {}

impl Solution {
    pub fn color_grid(n: i32, m: i32, sources: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut grid = vec![vec![0; m as usize]; n as usize];
        let mut heap = BinaryHeap::new();

        for s in sources {
            heap.push((Reverse(0), s[2], (s[0] as usize, s[1] as usize)));
        }

        while let Some((Reverse(t), color, (r, c))) = heap.pop() {
            if grid[r][c] != 0 {
                continue;
            }
            grid[r][c] = color;

            for (dr, dc) in [(-1, 0), (0, -1), (0, 1), (1, 0)].iter() {
                let (new_r, new_c) = (r as i32 + dr, c as i32 + dc);
                if !(0..n).contains(&new_r)
                    || !(0..m).contains(&new_c)
                    || grid[new_r as usize][new_c as usize] != 0
                {
                    continue;
                }
                heap.push((Reverse(t + 1), color, (new_r as usize, new_c as usize)));
            }
        }

        grid
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3905() {
        assert_eq!(
            Solution::color_grid(3, 3, vec![vec![0, 0, 1], vec![2, 2, 2]]),
            vec![vec![1, 1, 2], vec![1, 2, 2], vec![2, 2, 2]]
        );
        assert_eq!(
            Solution::color_grid(3, 3, vec![vec![0, 1, 3], vec![1, 1, 5]]),
            vec![vec![3, 3, 3], vec![5, 5, 5], vec![5, 5, 5]]
        );
        assert_eq!(
            Solution::color_grid(2, 2, vec![vec![1, 1, 5]]),
            vec![vec![5, 5], vec![5, 5]]
        );
    }
}

fn main() {}
