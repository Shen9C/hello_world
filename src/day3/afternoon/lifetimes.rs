pub fn run() {
    println!("\n--- Lifetimes Exercises ---");
    
    let string1 = String::from("long string is long");
    let string2 = String::from("xyz");
    let result = longest_with_an_announcement(string1.as_str(), string2.as_str());
    println!("Longest string: {}", result);
    
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let i = ImportantExcerpt { part: first_sentence };
    println!("Important excerpt: {}", i.part);
    
    let a = 5;
    let r = &a;
    println!("r: {}", r);
    
    let string1 = String::from("hello");
    let string2 = String::from("world");
    let result = longest_with_lifetimes(&string1, &string2);
    println!("Longest: {}", result);
    
    let str1 = "abc";
    let str2 = "defgh";
    let result = longest_with_lifetimes(str1, str2);
    println!("Longest static: {}", result);
    
    let s = String::from("test");
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);
    
    let mut s = String::from("hello");
    let r = &mut s;
    *r = String::from("world");
    println!("s: {}", s);
}

fn longest_with_an_announcement<'a>(x: &'a str, y: &'a str) -> &'a str {
    println!("Announcement! Comparing strings.");
    if x.len() > y.len() { x } else { y }
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}

fn longest_with_lifetimes<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_lifetime_function() {
        let s1 = String::from("hello");
        let s2 = String::from("world");
        let result = longest_with_lifetimes(&s1, &s2);
        assert!(result == "hello" || result == "world");
    }
    
    #[test]
    fn test_lifetime_struct() {
        let s = String::from("test");
        let excerpt = ImportantExcerpt { part: &s };
        assert_eq!(excerpt.part, "test");
    }
    
    #[test]
    fn test_lifetime_impl() {
        let s = String::from("part");
        let excerpt = ImportantExcerpt { part: &s };
        assert_eq!(excerpt.level(), 3);
        assert_eq!(excerpt.announce_and_return_part("Hi"), "part");
    }
}