# Increasing Array – Two Algorithms in Rust

## Overview

Solves the Increasing Array problem using two different approaches:
1. **Greedy with Copy** – modifies a local copy of the array
2. **Greedy with Tracking** – no mutation, tracks the highest value seen

The goal is to make the array non‑decreasing – each element must be at least as large as the one before it – by only increasing elements. Each increment costs 1 move, and the objective is to minimize the total moves.

---

## Algorithms

### 1. Greedy with Copy (`greedy_with_copy`)

Makes a copy of the input array and walks through it. If a value is smaller than the previous one, it is raised to match the previous value, and the difference is added to the total moves.

**Time:** O(n) – one pass through the array  
**Space:** O(n) – due to the copy of the array

---

### 2. Greedy with Tracking (`greedy_tracking`)

Scans the array once without modifying it. Keeps track of the highest value seen so far. If the current value is below that, the shortage is added to the total moves. If the current value is higher, it becomes the new highest value.

**Time:** O(n) – one pass through the array  
**Space:** O(1) – only two integers are stored

---

## Benchmark

The benchmark runs both algorithms on **all CSES test cases**. It reads each `.in` file from `tests/inout/`, measures execution time for both algorithms, and prints a comparison table.

```bash
cargo run --release --bin bench
```

**Results(n=20000):**

| n | Copy (ms) | Tracking (ms) | Diff (ms) |
|---|---|---|---|
| 200000 | 0.71 | 0.31 | 0.41|
| 200000 | 1.04 | 0.45 | 0.59 |
| 200000 | 0.75 | 0.33 | 0.42 |

The tracking version is faster for large arrays (n = 200,000).

---

## Why Tracking is Faster

### 1. Memory Allocation

The copy version allocates a new `Vec` and copies all elements. This takes time and uses extra memory. The tracking version does not allocate anything – it just reads the array.

### 2. Cache Behaviour

The copy version writes to the new array, which causes more cache usage and may causes misses. The tracking version only reads from the original array, which is more cache-friendly.

### 3. Time Complexity

Both algorithms are O(n). However, the copy version has an **overhead** from:
- Allocating memory
- Copying elements
- Writing to the copy

The tracking version has no such overhead – it simply reads and compares.

**Conclusion:** The tracking version is faster and uses less memory because it avoids copying the array. The difference is small for small `n` but becomes noticeable for larger arrays.

---

## How to Run

### Run the main program
```bash
echo "5 3 2 5 1 7" | cargo run
```

### Run the benchmark
```bash
cargo run --release --bin bench
```

### Run tests
```bash
cargo test
```