// NOTE:Convert a string to spinal case. Spinal case is all-lowercase-words-joined-by-dashes.

#[allow(dead_code)]
#[allow(unused_variables)]
fn spinal_case(s: String) -> String {
    unimplemented!()
}

fn solution1(s: String) -> String {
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

fn solution2(s: String) -> String {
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

    #[test]
    fn test1() {
        assert_eq!(
            spinal_case("This Is Spinal Tap".to_string()),
            "this-is-spinal-tap"
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            spinal_case("thisIsSpinalTap".to_string()),
            "this-is-spinal-tap"
        );
    }

    #[test]
    fn test3() {
        assert_eq!(
            spinal_case("The_Andy_Griffith_Show".to_string()),
            "the-andy-griffith-show"
        );
    }

    #[test]
    fn test4() {
        assert_eq!(
            spinal_case("Teletubbies say Eh-oh".to_string()),
            "teletubbies-say-eh-oh"
        );
    }
}
