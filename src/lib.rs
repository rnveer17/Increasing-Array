// ============================================================
// Algorithm 1: Greedy with Copy (Mutates a local copy)
// ============================================================
// Makes a copy of the input array and walks through it.
// If a value is smaller than the previous one, it is raised
// to match the previous value, and the difference is added
// to the total moves.
//
// Time: O(n) | Space: O(n)
// ============================================================
pub fn greedy_with_copy(arr: &[i64]) -> i64 {
    if arr.is_empty() {
        return 0;
    }
    let mut data = arr.to_vec();       // local copy
    let mut operations = 0;

    for i in 1..data.len() {
        if data[i] < data[i - 1] {
            let diff = data[i - 1] - data[i];
            operations += diff;
            data[i] = data[i - 1];
        }
    }
    operations
}

// ============================================================
// Algorithm 2: Greedy with Tracking (No mutation)
// ============================================================
// Scans the array once without modifying it.
// Keeps track of the highest value seen so far.
// If the current value is below that, the shortage is added
// to the total moves. If it's higher, it becomes the new highest.
//
// Time: O(n) | Space: O(1)
// ============================================================
pub fn greedy_tracking(arr: &[i64]) -> i64 {
    if arr.is_empty() {
        return 0;
    }
    let mut operations = 0;
    let mut highest = arr[0];

    for &val in arr.iter().skip(1) {
        if val < highest {
            operations += highest - val;
        } else {
            highest = val;
        }
    }
    operations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = vec![3, 2, 5, 1, 7];
        assert_eq!(greedy_with_copy(&input), 5);
        assert_eq!(greedy_tracking(&input), 5);
    }

    #[test]
    fn test_already_sorted() {
        let input = vec![1, 2, 3, 4, 5];
        assert_eq!(greedy_with_copy(&input), 0);
        assert_eq!(greedy_tracking(&input), 0);
    }

    #[test]
    fn test_reverse_sorted() {
        let input = vec![5, 4, 3, 2, 1];
        assert_eq!(greedy_with_copy(&input), 10);
        assert_eq!(greedy_tracking(&input), 10);
    }

    #[test]
    fn test_flat() {
        let input = vec![5, 5, 5, 5];
        assert_eq!(greedy_with_copy(&input), 0);
        assert_eq!(greedy_tracking(&input), 0);
    }

    #[test]
    fn test_single() {
        let input = vec![42];
        assert_eq!(greedy_with_copy(&input), 0);
        assert_eq!(greedy_tracking(&input), 0);
    }

    #[test]
    fn test_empty() {
        let empty: Vec<i64> = vec![];
        assert_eq!(greedy_with_copy(&empty), 0);
        assert_eq!(greedy_tracking(&empty), 0);
    }

    #[test]
    fn test_random_pattern() {
        let input = vec![10, 1, 9, 2, 8, 3];
        assert_eq!(greedy_with_copy(&input), 27);
        assert_eq!(greedy_tracking(&input), 27);
    }
}