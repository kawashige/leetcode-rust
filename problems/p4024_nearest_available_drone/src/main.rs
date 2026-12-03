pub struct Solution {}

impl Solution {
    pub fn nearest_drone(drones: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
        let mut result = -1;
        let mut min_distance = std::i32::MAX;

        for i in 0..drones.len() {
            let d = (drones[i][0] - target[0]).abs() + (drones[i][1] - target[1]).abs();
            if d <= drones[i][2] && d < min_distance {
                result = i as i32;
                min_distance = d;
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4024() {
        assert_eq!(
            Solution::nearest_drone(vec![vec![0, 0, 8], vec![2, 2, 9]], vec![3, 4]),
            1
        );
        assert_eq!(
            Solution::nearest_drone(
                vec![vec![2, 1, 5], vec![4, 4, 5], vec![6, 6, 8]],
                vec![5, 5]
            ),
            1
        );
        assert_eq!(Solution::nearest_drone(vec![vec![4, 4, 5]], vec![8, 6]), -1);
    }
}

fn main() {}
