pub struct Solution {}

impl Solution {
    pub fn count_special_integers(nums: Vec<i32>) -> i32 {
        let mut found = vec![false; 101];
        let mut is_special = vec![false; 101];
        found[nums[0] as usize] = true;
        is_special[nums[0] as usize] = true;
        for i in 1..nums.len() {
            if nums[i - 1] == nums[i] {
                continue;
            }
            if found[nums[i] as usize] {
                is_special[nums[i] as usize] = false;
            } else {
                found[nums[i] as usize] = true;
                is_special[nums[i] as usize] = true;
            }
        }

        is_special.into_iter().filter(|x| *x).count() as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4038() {
        assert_eq!(Solution::count_special_integers(vec![1, 2, 2, 1]), 1);
        assert_eq!(Solution::count_special_integers(vec![3, 3, 1, 2, 2, 1]), 2);
    }
}

fn main() {}
