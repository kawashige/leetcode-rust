pub struct Solution {}

impl Solution {
    pub fn elevator_requests(n: i32, requests: Vec<i32>) -> i32 {
        let mut time = 0;
        let mut floor = 0;

        for r in requests {
            time += (r - floor).abs();
            floor = r;
        }

        time
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_4020() {
        assert_eq!(Solution::elevator_requests(5, vec![2, 1, 4, 3]), 7);
        assert_eq!(Solution::elevator_requests(3, vec![2, 0, 0]), 4);
    }
}

fn main() {}
