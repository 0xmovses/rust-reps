// 1.1 — Two Sum — reference solution
//
// Flow: walk the array once. At each element, ask "have I already seen
// the number that completes the pair?" (target - current). If yes,
// return both indices. If no, remember this number's index and move on.
// One HashMap does double duty as both "seen set" and "index lookup".

use std::collections::HashMap;

pub fn two_sum(nums: &[i32], target: i32) -> Vec<usize> {
    let mut seen: HashMap<i32, usize> = HashMap::new();

    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = seen.get(&complement) {
            return vec![j, i];
        }
        seen.insert(num, i);
    }

    panic!("no two sum solution found");
}
