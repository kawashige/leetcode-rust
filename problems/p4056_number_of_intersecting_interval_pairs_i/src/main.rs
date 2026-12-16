pub struct Solution {}

impl Solution {
    pub fn count_intersecting_intervals(intervals: Vec<Vec<i32>>) -> i32 {
        let mut result = 0;

        for i in 0..intervals.len() {
            for j in 0..i {
                if intervals[i][1].min(intervals[j][1]) < intervals[i][0].max(intervals[j][0]) {
                    continue;
                }
                result += 1;
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4056() {
        assert_eq!(
            Solution::count_intersecting_intervals(vec![vec![1, 2], vec![2, 3], vec![3, 4]]),
            2
        );
        assert_eq!(
            Solution::count_intersecting_intervals(vec![vec![1, 5], vec![2, 4], vec![3, 6]]),
            3
        );
        assert_eq!(
            Solution::count_intersecting_intervals(vec![vec![1, 2], vec![3, 4], vec![5, 6]]),
            0
        );
    }
}

fn main() {}
