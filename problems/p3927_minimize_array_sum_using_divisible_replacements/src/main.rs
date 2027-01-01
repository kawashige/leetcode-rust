pub struct Solution {}

impl Solution {
    pub fn min_array_sum(nums: Vec<i32>) -> i64 {
        let mut count = vec![0; 100_001];
        let n = nums.len();

        for n in nums {
            count[n as usize] += 1;
        }

        if 0 < count[1] {
            return n as i64;
        }

        let mut result = 0;

        for i in 2..count.len() {
            if 0 < count[i] {
                for j in (i..count.len()).step_by(i) {
                    result += i as i64 * count[j] as i64;
                    count[j] = 0;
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
    fn test_3927() {
        assert_eq!(Solution::min_array_sum(vec![3, 6, 2]), 7);
        assert_eq!(Solution::min_array_sum(vec![4, 2, 8, 3]), 9);
        assert_eq!(Solution::min_array_sum(vec![7, 5, 9]), 21);
    }
}

fn main() {}
