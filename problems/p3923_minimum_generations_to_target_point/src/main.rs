use std::collections::HashSet;

pub struct Solution {}

impl Solution {
    pub fn min_generations(points: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
        let mut set = points
            .into_iter()
            .map(|p| (p[0], p[1], p[2]))
            .collect::<HashSet<_>>();
        let target = (target[0], target[1], target[2]);

        for k in 0.. {
            if set.contains(&target) {
                return k;
            }
            let mut new_set = set.clone();
            for p1 in &set {
                for p2 in &set {
                    if p1 != p2 {
                        new_set.insert(((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2, (p1.2 + p2.2) / 2));
                    }
                }
            }
            if set.len() == new_set.len() {
                break;
            }
            set = new_set;
        }

        -1
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3923() {
        assert_eq!(
            Solution::min_generations(vec![vec![0, 0, 0], vec![6, 6, 6]], vec![3, 3, 3]),
            1
        );
        assert_eq!(
            Solution::min_generations(vec![vec![0, 0, 0], vec![5, 5, 5]], vec![1, 1, 1]),
            2
        );
        assert_eq!(
            Solution::min_generations(
                vec![vec![0, 0, 0], vec![2, 2, 2], vec![3, 3, 3]],
                vec![2, 2, 2]
            ),
            0
        );
    }
}

fn main() {}
