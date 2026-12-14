// NOTE: Compare two arrays and return a new array with any items only found in one of the two given arrays,
//       but not both. In other words, return the symmetric difference of the two arrays.

// NOTE: You can return the array with its elements in any order.

#[allow(dead_code)]
#[allow(unused_variables)]
fn diff_array<'a>(arr1: Vec<&'a str>, arr2: Vec<&'a str>) -> Vec<&'a str> {
    let mut res: Vec<&str> = Vec::new();

    for string in arr1 {
        res.push(string);
    }

    for string in arr2 {
        if res.contains(&string) {
            let idx = res.iter().position(|&x| x == string).unwrap();

            res.remove(idx);
        } else {
            res.push(string);
        }
    }

    res.sort_by(|a,b| a.to_lowercase().cmp(&b.to_lowercase()));
    res
}

fn solution1<'a>(arr1: Vec<&'a str>, arr2: Vec<&'a str>) -> Vec<&'a str> {
    let mut res: Vec<&str> = Vec::new();

    for element in arr1 {
        res.push(element);
    }

    for element in arr2 {
        res.retain(|&x| x != element);
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every test below runs once for each solution listed here.
    crate::test_solutions!([diff_array, solution1], {
        #[test]
        fn test1() {
            let arr1 = vec![
                "diorite",
                "andesite",
                "grass",
                "dirt",
                "pink wool",
                "dead shrub",
            ];
            let arr2 = vec!["diorite", "andesite", "grass", "dirt", "dead shrub"];

            assert_eq!(solution(arr1, arr2), ["pink wool"]);
        }

        #[test]
        fn test2() {
            let arr1 = vec!["andesite", "grass", "dirt", "pink wool", "dead shrub"];
            let arr2 = vec!["diorite", "andesite", "grass", "dirt", "dead shrub"];
            let mut answer = solution(arr1, arr2);
            answer.sort_unstable();
            assert_eq!(answer, ["diorite", "pink wool"]);
        }

        #[test]
        fn test3() {
            let arr1 = vec!["andesite", "grass", "dirt", "dead shrub"];
            let arr2 = vec!["andesite", "grass", "dirt", "dead shrub"];

            assert_eq!(solution(arr1, arr2).len(), 0);
        }
    });
}
