pub struct Solution {}

impl Solution {
    pub fn count(k: i32, x: i32) -> i32 {
        if x <= 0 {
            return 0;
        }
        let mut ok = 1;
        let mut ng = x + 1;

        while ok + 1 < ng {
            let mid = (ok + ng) / 2;
            let mut roots = 1_i32;
            for _ in 0..k {
                roots = roots.saturating_mul(mid);
            }
            if roots <= x { ok = mid } else { ng = mid }
        }

        ok
    }

    pub fn count_kth_roots(l: i32, r: i32, k: i32) -> i32 {
        Self::count(k, r) + if l == 0 { 1 } else { -Self::count(k, l - 1) }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3932() {
        assert_eq!(Solution::count_kth_roots(0, 26, 2), 6);
        assert_eq!(Solution::count_kth_roots(1, 9, 3), 2);
        assert_eq!(Solution::count_kth_roots(8, 30, 2), 3);
    }
}

fn main() {}
