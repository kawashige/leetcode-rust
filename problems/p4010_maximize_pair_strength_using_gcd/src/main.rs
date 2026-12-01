pub struct Solution {}
pub fn gcd(m: i32, n: i32) -> i32 {
    if m == 0 {
        return n;
    } else {
        gcd(n % m, m)
    }
}
impl Solution {
    pub fn max_pair_strength(nums: Vec<i32>) -> i64 {
        let mut result = 0;

        for i in 0..nums.len() {
            for j in 0..i {
                let g = gcd(nums[i], nums[j]) as i64;
                let strength = (nums[i] as i64 * nums[j] as i64) / (g * g);
                result = result.max(strength);
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4010() {
        assert_eq!(Solution::max_pair_strength(vec![2, 3, 5]), 15);
        assert_eq!(Solution::max_pair_strength(vec![4, 6, 8]), 12);
        assert_eq!(Solution::max_pair_strength(vec![3, 3]), 1);
    }
}

fn main() {}
