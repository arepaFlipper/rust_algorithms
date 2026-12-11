// NOTE:We'll pass you an array of two numbers.
//      Return the sum of those two numbers plus the sum of all the numbers between them.
//      The lowest number will not always come first.
//      For example, sumAll([4,1]) should return 10 because sum of all the numbers between 1 and 4 (both inclusive) is 10.

use std::ops::Range;

#[allow(dead_code)]
#[allow(unused_variables)]
pub fn sum_all(arr: &mut [i32; 2]) -> i32 {
    arr.sort();
    (arr[0]..=arr[1]).sum()
}

pub fn solution1(arr: &mut [i32; 2]) -> i32 {
    arr.sort();
    println!("  arr: {:?}", arr);
    let range: Range<i32> = (arr[0]..arr[1]+1).into();
    // let range: Range<i32> = (arr[0]..=arr[1]).into(); ❌ `..=` produces a different type, which
    //                                                      causes a type mismatch with your explicit `Range<i32>` annotation
    println!("arr: {:?}, range: {:?}", arr, range);
    let sum: i32 = range.sum();
    println!(" sum: {sum}");
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every test below runs once for each solution listed here.
    crate::test_solutions!([sum_all, solution1], {
        #[test]
        fn test1() {
            let mut arg = [1, 4];

            assert_eq!(solution(&mut arg), 10);
        }

        #[test]
        fn test2() {
            let mut arg = [4, 1];

            assert_eq!(solution(&mut arg), 10);
        }

        #[test]
        fn test3() {
            let mut arg = [5, 10];

            assert_eq!(solution(&mut arg), 45);
        }

        #[test]
        fn test4() {
            let mut arg = [10, 5];

            assert_eq!(solution(&mut arg), 45);
        }
    });
}
