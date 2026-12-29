pub struct Solution {}

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut pre = vec![0usize; n];
        for e in edges {
            pre[e[1] as usize] |= 1 << e[0];
        }

        let mut f = vec![-1; 1 << n];
        f[0] = 0;
        for s in 0..f.len() {
            if f[s] == -1 {
                continue;
            }
            let pos = s.count_ones() as i32 + 1;
            for v in 0..n {
                if s >> v & 1 != 0 || s & pre[v] != pre[v] {
                    continue;
                }
                let t = s | (1 << v);
                f[t] = f[t].max(f[s] + pos * score[v]);
            }
        }
        f[(1 << n) - 1]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3530() {
        assert_eq!(Solution::max_profit(2, vec![vec![0, 1]], vec![2, 3]), 8);
        assert_eq!(
            Solution::max_profit(3, vec![vec![0, 1], vec![0, 2]], vec![1, 6, 3]),
            25
        );
    }
}

fn main() {}
