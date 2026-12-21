// Convert the characters &, <, >, " (double quote), and ' (apostrophe),
// &: &amp
// <: &lt
// >: &gt
// ": &quot
// ': &apos
// in a string to their corresponding HTML entities.

use std::collections::HashMap;

const ENTITIES: [(char, &str); 5] = [
    ('&', "&amp;"),
    ('<', "&lt;"),
    ('>', "&gt;"),
    ('"', "&quot;"),
    ('\'', "&apos;"),
];

// Some characters and their corresponding HTML entities
#[allow(dead_code)]
#[allow(unused_variables)]
fn convert_html(s: &str) -> String {
    let mut result: String = String::from(s);
    for (c, e) in ENTITIES {
        result = result.replace(c, e);
    }
    result
}

fn solution1(s: &str) -> String {
    let mut res: String = s.to_string();
    for (old, new) in ENTITIES {
        res = res.replace(old, new);
        println!("res: {}, old: {}, new: {}", res, old, new);
    }

    res
}

fn solution2(s: &str) -> String {
    let html_eq = HashMap::from(ENTITIES); // 😚 Beautiful !!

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

fn solution3(s: &str) -> String {
    let mut res: String = s.to_string();
    res = res.replace('&', "&amp;").to_string(); // 🚨 Due to random hashMap iteration we ensure
                                                 // 👆🏻 this replacement first
    for (old, new) in ENTITIES {
        res = res.replace(old, new).to_string();
        println!("res: {:?}", res);
    }

    res.to_string()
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
