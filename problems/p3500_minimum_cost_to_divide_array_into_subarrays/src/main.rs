pub struct Solution {}

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let k = k as i64;
        let mut dp = vec![std::i64::MAX; nums.len() + 1];
        dp[nums.len()] = 0;
        let mut acc_nums = vec![0; nums.len()];
        acc_nums[0] = nums[0] as i64;
        for i in 1..nums.len() {
            acc_nums[i] += acc_nums[i - 1] + nums[i] as i64;
        }
        let mut acc_cost = vec![0; cost.len() + 1];
        for i in (0..cost.len()).rev() {
            acc_cost[i] += acc_cost[i + 1] + cost[i] as i64;
        }

        for i in (0..nums.len()).rev() {
            let mut c2 = 0;
            for j in i..nums.len() {
                c2 += cost[j] as i64;
                dp[i] = dp[i].min((acc_nums[j] + k) * c2 + acc_cost[j + 1] * k + dp[j + 1]);
            }
        }

        dp[0]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3500() {
        assert_eq!(Solution::minimum_cost(vec![3, 1, 4], vec![4, 6, 6], 1), 110);
        assert_eq!(
            Solution::minimum_cost(
                vec![4, 8, 5, 1, 14, 2, 2, 12, 1],
                vec![7, 2, 8, 4, 2, 2, 1, 1, 2],
                7
            ),
            985
        );
    }
}

fn main() {}
