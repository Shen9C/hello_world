pub fn run() {
    println!("\n--- Smart Pointers Exercises ---");
    
    let b = Box::new(5);
    println!("b contains: {}", b);
    println!("*b = {}", *b);
    
    enum List {
        Cons(i32, Box<List>),
        Nil,
    }
    
    use List::{Cons, Nil};
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    
    let x = Rc::new(5);
    let y = Rc::clone(&x);
    let z = Rc::clone(&x);
    println!("x = {}, y = {}, z = {}", x, y, z);
    println!("Reference count: {}", Rc::strong_count(&x));
    
    struct Node {
        value: i32,
        children: Vec<Rc<Node>>,
    }
    
    let leaf = Rc::new(Node {
        value: 3,
        children: vec![],
    });
    
    let branch = Rc::new(Node {
        value: 5,
        children: vec![Rc::clone(&leaf)],
    });
    
    println!("Leaf count: {}", Rc::strong_count(&leaf));
    
    let data = RefCell::new(5);
    {
        let mut mutable = data.borrow_mut();
        *mutable = 10;
    }
    println!("Data: {}", data.borrow());
    
    struct Config {
        settings: RefCell<std::collections::HashMap<String, String>>,
    }
    
    let config = Config {
        settings: RefCell::new(std::collections::HashMap::new()),
    };
    
    config.settings.borrow_mut().insert(String::from("theme"), String::from("dark"));
    println!("Theme: {}", config.settings.borrow().get("theme").unwrap());
    
    let ptr = Box::new(42);
    let raw_ptr = Box::into_raw(ptr);
    unsafe {
        println!("Raw ptr value: {}", *raw_ptr);
        drop(Box::from_raw(raw_ptr));
    }
}

use std::rc::Rc;
use std::cell::RefCell;

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::cell::RefCell;
    
    #[test]
    fn test_box() {
        let b = Box::new(42);
        assert_eq!(*b, 42);
    }
    
    #[test]
    fn test_rc() {
        let x = Rc::new(10);
        let y = Rc::clone(&x);
        assert_eq!(Rc::strong_count(&x), 2);
        assert_eq!(*y, 10);
    }
    
    #[test]
    fn test_refcell() {
        let data = RefCell::new(5);
        {
            let mut borrow = data.borrow_mut();
            *borrow = 7;
        }
        assert_eq!(*data.borrow(), 7);
    }
}