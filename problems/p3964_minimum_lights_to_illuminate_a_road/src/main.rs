pub struct Solution {}

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let mut is_illuminated = vec![false; lights.len()];
        let mut x = -1;
        for i in 0..lights.len() {
            if 0 < lights[i] {
                x = (i as i32 + lights[i]).max(x);
            }
            if i as i32 <= x {
                is_illuminated[i] = true;
            }
        }
        let mut x = lights.len() as i32;
        for i in (0..lights.len()).rev() {
            if 0 < lights[i] {
                x = (i as i32 - lights[i]).min(x);
            }
            if x <= i as i32 {
                is_illuminated[i] = true;
            }
        }

        let mut result = 0;

        for i in 0..is_illuminated.len() {
            if !is_illuminated[i] {
                result += 1;
                for j in i..(i + 3).min(is_illuminated.len()) {
                    is_illuminated[j] = true;
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_3964() {
        assert_eq!(Solution::min_lights(vec![0, 0, 0, 0]), 2);
        assert_eq!(Solution::min_lights(vec![0, 0, 0, 2, 0]), 1);
    }
}

fn main() {}
