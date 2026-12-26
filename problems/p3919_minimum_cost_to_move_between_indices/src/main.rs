pub struct Solution {}

impl Solution {
    pub fn min_cost(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        let mut closest = vec![0; nums.len()];
        closest[0] = 1;
        closest[nums.len() - 1] = closest.len() - 2;
        for i in 1..nums.len() - 1 {
            closest[i] = if nums[i] - nums[i - 1] <= nums[i + 1] - nums[i] {
                i - 1
            } else {
                i + 1
            };
        }

        let mut cost_l_to_r = vec![0; nums.len()];
        cost_l_to_r[1] = 1;
        for i in 2..nums.len() {
            cost_l_to_r[i] = cost_l_to_r[i - 1]
                + if closest[i - 1] == i {
                    1
                } else {
                    nums[i] - nums[i - 1]
                };
        }
        let mut cost_r_to_l = vec![0; nums.len()];
        cost_r_to_l[nums.len() - 2] = 1;
        for i in (0..nums.len() - 2).rev() {
            cost_r_to_l[i] = cost_r_to_l[i + 1]
                + if closest[i + 1] == i {
                    1
                } else {
                    nums[i + 1] - nums[i]
                };
        }

        queries
            .into_iter()
            .map(|q| {
                if q[0] == q[1] {
                    0
                } else if q[0] < q[1] {
                    cost_l_to_r[q[1] as usize] - cost_l_to_r[q[0] as usize]
                } else {
                    cost_r_to_l[q[1] as usize] - cost_r_to_l[q[0] as usize]
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3919() {
        assert_eq!(
            Solution::min_cost(vec![-2, 2, 6], vec![vec![0, 2]]),
            vec![5]
        );
        assert_eq!(
            Solution::min_cost(vec![-5, -2, 3], vec![vec![0, 2], vec![2, 0], vec![1, 2]]),
            vec![6, 2, 5]
        );
        assert_eq!(
            Solution::min_cost(vec![0, 2, 3, 9], vec![vec![3, 0], vec![1, 2], vec![2, 0]]),
            vec![4, 1, 3]
        );
    }
}

fn main() {}
