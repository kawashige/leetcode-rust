pub struct Solution {}

impl Solution {
    pub fn rearrange_array(nums: Vec<i32>) -> Vec<i32> {
        let mut count = [0; 101];
        let mut result = Vec::new();
        for n in nums {
            count[n as usize] += 1;
            result.push((count[n as usize], n));
        }
        result.sort_unstable();
        result.into_iter().map(|(_, x)| x).collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4065() {
        assert_eq!(
            Solution::rearrange_array(vec![3, 1, 3, 2, 1, 3]),
            vec![1, 2, 3, 1, 3, 3]
        );
        assert_eq!(
            Solution::rearrange_array(vec![7, 7, 4, 4, 4]),
            vec![4, 7, 4, 7, 4]
        );
    }
}

fn main() {}
