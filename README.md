# Rust Algorithms and Data Structures

This is a Rust equivalent to [FreeCodeCamp's JavaScript Algorithms and Data Structures course](https://www.freecodecamp.org/learn/javascript-algorithms-and-data-structures/) (section ["Intermediate Algorithm Scripting"](https://www.freecodecamp.org/learn/javascript-algorithms-and-data-structures/#intermediate-algorithm-scripting)).

## Install

First clone the repository to your desired destination:

```
git clone git@github.com:3rfaan/rust_algorithms.git && cd rust_algorithms
```

Then you can run the following command while in the folder `rust_algorithms`:

```
cargo run
```

There will be a list of all exercises in the same order as on the FCC website. You can then enter the number of the exercise you want to see the tests. If you want to see the result of all tests just type in `all`. To exit the program type `0`.

## Testing multiple solutions

You can write several solutions for one exercise and run the same tests on each one. List the solutions in `test_solutions!`, and call the solution under test as `solution(...)` inside the tests:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    crate::test_solutions!([sum_all, solution1], {
        #[test]
        fn test1() {
            assert_eq!(solution(&mut [1, 4]), 10);
        }
    });
}
```

Every solution is reported separately (`tests::solution1::test1`), followed by a summary such as `✅ sum_all: 4/4 passed`.
