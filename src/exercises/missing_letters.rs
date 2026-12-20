// Find the missing letter in the passed letter range and return it.

// If all letters are present in the range, return undefined.

#[allow(dead_code)]
#[allow(unused_variables)]

fn fear_not_letter(s: &str) -> Option<char> {
    let mut curr_char_code: u8 = s.chars().next()? as u8;
    println!(" curr_char_code: {curr_char_code}");
    let mut missing = None;

    for c in s.chars() {
        if c as u8 == curr_char_code {
            curr_char_code += 1;
        } else {
            missing = Some(curr_char_code as char);
            break;
        }
    }
    missing
}

fn solution1(s: &str) -> Option<char> {
    let chars: Vec<u8> = s.chars().map(|c| c as u8).collect();
    let mut prev = *chars.first()?;
    println!(" chars: {:?}, prev: {}", chars, prev);
    for &code in chars.iter().skip(1) {
        println!(" code: {}", code);
        if code != prev + 1 {
            return Some((prev + 1) as char);
        } else {
            prev = code;
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(fear_not_letter("abce"), Some('d'));
    }

    #[test]
    fn test2() {
        assert_eq!(fear_not_letter("abcdefghjklmno"), Some('i'));
    }

    #[test]
    fn test3() {
        assert_eq!(fear_not_letter("stvwx"), Some('u'));
    }

    #[test]
    fn test4() {
        assert_eq!(fear_not_letter("bcdf"), Some('e'));
    }

    #[test]
    fn test5() {
        assert_eq!(fear_not_letter("abcdefghijklmnopqrstuvwxyz"), None);
    }
}
