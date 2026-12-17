pub struct Solution {}

impl Solution {
    pub fn min_queen_moves(source: Vec<i32>, target: Vec<i32>) -> i32 {
        if source[0] == target[0] && source[1] == target[1] {
            0
        } else if source[0] == target[0]
            || source[1] == target[1]
            || source[0] + source[1] == target[0] + target[1]
            || source[0] - target[0] == source[1] - target[1]
        {
            1
        } else {
            2
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4061() {
        assert_eq!(Solution::min_queen_moves(vec![8, 1], vec![1, 8]), 1);
        assert_eq!(Solution::min_queen_moves(vec![4, 2], vec![1, 3]), 2);
        assert_eq!(Solution::min_queen_moves(vec![1, 1], vec![1, 1]), 0);
    }
}

fn main() {}
