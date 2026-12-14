// NOTE:Convert a string to spinal case. Spinal case is all-lowercase-words-joined-by-dashes.

use regex::Regex;

#[allow(dead_code)]
#[allow(unused_variables)]
fn spinal_case(s: String) -> String {
    let mut res: String = s.clone();
    println!(" 🧃 res: {res}"); // 🧃 Print initial string

    // 🫙 Match a lowercase letter followed immediately by an uppercase letter
    let re = Regex::new(r"(?P<lower>[a-z])(?P<upper>[A-Z])").unwrap();

    res = re.replace_all(&res, "${lower} ${upper}").to_string(); // 🫙 Insert a space between camelCase boundaries
    println!(" 🫙 res: {res}");

    let re = Regex::new(r"\s|_").unwrap(); // 🏺 Match whitespace or underscores
    res = re
        .split(&res) // 🏺 Split the string into word slices at spaces and underscores
        .collect::<Vec<&str>>() // 🏺 Collect word slices into a Vec<&str> ["This", "Is", "Spinal", "Tap"]
        .into_iter()
        .map(|word| word.to_lowercase()) // 🏺 Convert each word to lowercase
        .collect::<Vec<String>>() // 🏺 Collect lowercase words into a Vec<String>
        .join("-"); // 🏺 Join all words together with hyphens
    println!(" 🏺 res: {res}");

    res
}

fn solution1(mut s: String) -> String {
    let re = Regex::new(r"(?P<lower>[a-z])(?P<upper>[A-Z])").unwrap();

    s = re.replace_all(&s, "${lower} ${upper}").to_string();

    let re = Regex::new(r"\s|_").unwrap();
    re.split(&s)
        .collect::<Vec<&str>>()
        .into_iter()
        .map(|s| s.to_lowercase())
        .collect::<Vec<String>>()
        .join("-")
}

fn solution2(s: String) -> String {
    let mut res: String = String::new();
    let camel_case: bool = !s.contains(' ') && !s.contains('_') && !s.contains('-');
    for c in s.chars() {
        if c == ' ' || c == '_' {
            res.push('-');
        } else if camel_case && c.is_uppercase() {
            res.push('-');
            res.push(c.to_ascii_lowercase());
        } else {
            res.push(c.to_ascii_lowercase());
        }
    }
    println!(" res: {:?}", res);
    res
}

fn solution3(s: String) -> String {
    let mut res: String = String::new();
    let camel_case: bool = !s.contains([' ', '_', '-']); // 🔧 refactor here
    for c in s.chars() {
        if c == ' ' || c == '_' {
            res.push('-');
        } else if camel_case && c.is_uppercase() {
            res.push('-');
            res.push(c.to_ascii_lowercase());
        } else {
            res.push(c.to_ascii_lowercase());
        }
    }
    println!(" res: {:?}", res);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every test below runs once for each solution listed here.
    crate::test_solutions!([spinal_case, solution1, solution2, solution3], {
        #[test]
        fn test1() {
            assert_eq!(
                solution("This Is Spinal Tap".to_string()),
                "this-is-spinal-tap"
            );
        }

        #[test]
        fn test2() {
            assert_eq!(
                solution("thisIsSpinalTap".to_string()),
                "this-is-spinal-tap"
            );
        }

        #[test]
        fn test3() {
            assert_eq!(
                solution("The_Andy_Griffith_Show".to_string()),
                "the-andy-griffith-show"
            );
        }

        #[test]
        fn test4() {
            assert_eq!(
                solution("Teletubbies say Eh-oh".to_string()),
                "teletubbies-say-eh-oh"
            );
        }
    });
}
