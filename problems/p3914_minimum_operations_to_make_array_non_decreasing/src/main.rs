pub struct Solution {}

impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i64 {
        let mut x = 0;
        for i in 1..nums.len() {
            let d = (nums[i - 1] as i64 - nums[i] as i64).max(0);
            x += d;
        }
        x
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3914() {
        assert_eq!(Solution::min_operations(vec![3, 3, 2, 1]), 2);
        assert_eq!(Solution::min_operations(vec![5, 1, 2, 3]), 4);
    }
}

fn main() {}
