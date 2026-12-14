// NOTE: You will be provided with an initial array (the first argument in the destroyer function),
// followed by one or more arguments. Remove all elements from the initial array that are of
// the same value as these arguments.

#[allow(dead_code)]
#[allow(unused_variables)]
fn destroyer(arr: &mut Vec<i32>, args: &[i32]) -> Vec<i32> {
    for arg in args {
        arr.retain(|&x| x != *arg);
    }
    println!(" arr: {:?}", arr);
    arr.to_vec()
}

fn solution1(arr: &mut Vec<i32>, args: &[i32]) -> Vec<i32> {
    arr.retain(|&num| { !args.contains(&num) });
    let res: Vec<i32> = arr.clone();
    println!(" res: {:?}", res);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every test below runs once for each solution listed here.
    crate::test_solutions!([destroyer, solution1], {
        #[test]
        fn test1() {
            let mut arr = vec![1, 2, 3, 1, 2, 3];
            let args = vec![2, 3];

            assert_eq!(solution(&mut arr, &args), [1, 1]);
        }

        #[test]
        fn test2() {
            let mut arr = vec![1, 2, 3, 5, 1, 2, 3];
            let args = vec![2, 3];

            assert_eq!(solution(&mut arr, &args), [1, 5, 1]);
        }

        #[test]
        fn test3() {
            let mut arr = vec![3, 5, 1, 2, 2];
            let args = vec![2, 3, 5];

            assert_eq!(solution(&mut arr, &args), [1]);
        }

        #[test]
        fn test4() {
            let mut arr = vec![2, 3, 2, 3];
            let args = vec![2, 3];

            assert_eq!(solution(&mut arr, &args).len(), 0);
        }
    });
}
