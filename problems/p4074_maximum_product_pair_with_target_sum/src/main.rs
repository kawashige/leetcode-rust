pub struct Solution {}

impl Solution {
    pub fn max_product_pair(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut result = vec![-1, -1];
        let mut max_product = std::i32::MIN;

        for i in 0..nums.len() {
            for j in 0..nums.len() {
                if i == j || nums[i] <= nums[j] || nums[i] + nums[j] != target {
                    continue;
                }
                let product = nums[i] * nums[j];
                if max_product < product {
                    result = vec![i as i32, j as i32];
                    max_product = product;
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4074() {
        assert_eq!(Solution::max_product_pair(vec![1, 2, 3, 4], 5), vec![2, 1]);
        assert_eq!(
            Solution::max_product_pair(vec![-3, -1, 4, 2], 1),
            vec![3, 1]
        );
        assert_eq!(Solution::max_product_pair(vec![3, 3, 5], 6), vec![-1, -1]);
    }
}

fn main() {}
