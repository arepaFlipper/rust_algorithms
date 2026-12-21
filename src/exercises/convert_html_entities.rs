// Convert the characters &, <, >, " (double quote), and ' (apostrophe),
// &: &amp
// <: &lt
// >: &gt
// ": &quot
// ': &apos
// in a string to their corresponding HTML entities.

use std::collections::HashMap;

// Some characters and their corresponding HTML entities
#[allow(dead_code)]
#[allow(unused_variables)]
fn convert_html(s: &str) -> String {
    let html_eq = HashMap::from([
        ('&', "&amp;"),
        ('<', "&lt;"),
        ('>', "&gt;"),
        ('"', "&quot;"),
        ('\'', "&apos;"),
    ]);

    let mut res: String = String::new();

    for c in s.chars() {
        if html_eq.contains_key(&c) {
            res.push_str(html_eq[&c]);
        } else {
            res.push(c);
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(convert_html("Dolce & Gabbana"), "Dolce &amp; Gabbana");
    }

    #[test]
    fn test2() {
        assert_eq!(
            convert_html("Hamburgers < Pizza < Tacos"),
            "Hamburgers &lt; Pizza &lt; Tacos"
        );
    }

    #[test]
    fn test3() {
        assert_eq!(convert_html("Sixty > twelve"), "Sixty &gt; twelve");
    }

    #[test]
    fn test4() {
        assert_eq!(
            convert_html("Stuff in \"quotation marks\""),
            "Stuff in &quot;quotation marks&quot;"
        );
    }

    #[test]
    fn test5() {
        assert_eq!(convert_html("Schindler's List"), "Schindler&apos;s List");
    }

    #[test]
    fn test6() {
        assert_eq!(convert_html("<>"), "&lt;&gt;");
    }

    #[test]
    fn test7() {
        assert_eq!(convert_html("abc"), "abc");
    }
}
