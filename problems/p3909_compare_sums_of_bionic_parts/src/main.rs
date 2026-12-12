pub struct Solution {}

impl Solution {
    pub fn compare_bitonic_sums(nums: Vec<i32>) -> i32 {
        let i = (1..nums.len() - 1)
            .find(|i| nums[i - 1] < nums[*i] && nums[i + 1] < nums[*i])
            .unwrap();
        let sum1 = (0..=i).map(|j| nums[j] as usize).sum::<usize>();
        let sum2 = (i..nums.len()).map(|j| nums[j] as usize).sum();

        if sum2 < sum1 {
            0
        } else if sum1 < sum2 {
            1
        } else {
            -1
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3909() {
        assert_eq!(Solution::compare_bitonic_sums(vec![1, 3, 2, 1]), 1);
        assert_eq!(Solution::compare_bitonic_sums(vec![2, 4, 5, 2]), 0);
        assert_eq!(Solution::compare_bitonic_sums(vec![1, 2, 4, 3]), -1);
    }
}

fn main() {}
