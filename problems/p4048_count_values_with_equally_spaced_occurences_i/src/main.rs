pub struct Solution {}

impl Solution {
    pub fn count_special_integers(nums: Vec<i32>) -> i32 {
        let mut indices = vec![vec![]; 101];
        for i in 0..nums.len() {
            indices[nums[i] as usize].push(i);
        }
        indices
            .into_iter()
            .filter(|v| v.len() == 3 && v[1] - v[0] == v[2] - v[1])
            .count() as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4048() {
        assert_eq!(
            Solution::count_special_integers(vec![1, 8, 1, 5, 1, 5, 8, 5]),
            2
        );
        assert_eq!(Solution::count_special_integers(vec![8, 8, 8, 8]), 0);
        assert_eq!(Solution::count_special_integers(vec![8, 6, 6, 8, 8]), 0);
    }
}

fn main() {}
