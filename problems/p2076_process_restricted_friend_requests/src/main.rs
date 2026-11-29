pub struct Solution {}
pub struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DisjointSet {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    pub fn root(&mut self, i: usize) -> usize {
        if self.parent[i] == i {
            return i;
        }

        let parent = self.root(self.parent[i]);
        self.parent[i] = parent;
        parent
    }

    pub fn unite(&mut self, i: usize, j: usize) {
        let mut parent_i = self.root(i);
        let mut parent_j = self.root(j);

        if parent_i == parent_j {
            return;
        }

        if self.size(parent_i) > self.size(parent_j) {
            std::mem::swap(&mut parent_i, &mut parent_j);
        }

        self.parent[parent_j] = parent_i;
        self.size[parent_i] += self.size[parent_j];
    }

    fn size(&mut self, i: usize) -> usize {
        let root = self.root(i);
        self.size[root]
    }
}

impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let mut disjoint_set = DisjointSet::new(n as usize);
        let mut result = Vec::with_capacity(requests.len());

        for req in requests {
            let p1 = disjoint_set.root(req[0] as usize);
            let p2 = disjoint_set.root(req[1] as usize);
            let mut can_unite = true;
            for res in &restrictions {
                let p3 = disjoint_set.root(res[0] as usize);
                let p4 = disjoint_set.root(res[1] as usize);
                if (p1 == p3 && p2 == p4) || (p1 == p4 && p2 == p3) {
                    can_unite = false;
                    break;
                } else {
                }
            }
            if can_unite {
                disjoint_set.unite(req[0] as usize, req[1] as usize);
            }
            result.push(can_unite);
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_2076() {
        assert_eq!(
            Solution::friend_requests(3, vec![vec![0, 1]], vec![vec![0, 2], vec![2, 1]]),
            vec![true, false]
        );
        assert_eq!(
            Solution::friend_requests(3, vec![vec![0, 1]], vec![vec![1, 2], vec![0, 2]]),
            vec![true, false]
        );
        assert_eq!(
            Solution::friend_requests(
                5,
                vec![vec![0, 1], vec![1, 2], vec![2, 3]],
                vec![vec![0, 4], vec![1, 2], vec![3, 1], vec![3, 4]]
            ),
            vec![true, false, true, false]
        );
    }
}

fn main() {}
