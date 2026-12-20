pub struct Solution {}

impl Solution {
    pub fn sum_of_primes_in_range(n: i32) -> i32 {
        let mut is_prime = vec![true; 1001];
        is_prime[0] = false;
        is_prime[1] = false;
        for i in 2..is_prime.len() {
            if is_prime.len() <= i * i {
                break;
            }
            if !is_prime[i] {
                continue;
            }
            for j in (i + i..is_prime.len()).step_by(i) {
                is_prime[j] = false;
            }
        }

        let r = n
            .to_string()
            .chars()
            .rev()
            .collect::<String>()
            .parse::<usize>()
            .unwrap();
        ((n as usize).min(r)..=r.max(n as usize))
            .map(|i| if is_prime[i] { i } else { 0 })
            .sum::<usize>() as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3918() {
        assert_eq!(Solution::sum_of_primes_in_range(13), 132);
        assert_eq!(Solution::sum_of_primes_in_range(10), 17);
        assert_eq!(Solution::sum_of_primes_in_range(8), 0);
    }
}

fn main() {}
