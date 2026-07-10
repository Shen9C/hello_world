pub fn run() {
    println!("\n--- Generics Exercises ---");
    
    fn largest<T: PartialOrd>(list: &[T]) -> &T {
        let mut largest = &list[0];
        for item in list {
            if item > largest {
                largest = item;
            }
        }
        largest
    }
    
    let number_list = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&number_list));
    
    let char_list = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&char_list));
    
    struct Point<T> {
        x: T,
        y: T,
    }
    
    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.5 };
    println!("Integer point: ({}, {})", integer_point.x, integer_point.y);
    println!("Float point: ({}, {})", float_point.x, float_point.y);
    
    struct MultiPoint<T, U> {
        x: T,
        y: U,
    }
    
    let mp = MultiPoint { x: 5, y: 3.14 };
    println!("Multi point: ({}, {})", mp.x, mp.y);
    
    #[derive(Debug)]
    enum CustomOption<T> {
        Some(T),
        None,
    }
    
    let some_int = CustomOption::Some(5);
    let some_str = CustomOption::Some("hello");
    println!("Some int: {:?}", some_int);
    println!("Some str: {:?}", some_str);
    
    trait Container<T> {
        fn new() -> Self;
        fn add(&mut self, item: T);
        fn get(&self, index: usize) -> std::option::Option<&T>;
    }
    
    struct VecContainer<T> {
        items: Vec<T>,
    }
    
    impl<T> Container<T> for VecContainer<T> {
        fn new() -> Self {
            VecContainer { items: Vec::new() }
        }
        
        fn add(&mut self, item: T) {
            self.items.push(item);
        }
        
        fn get(&self, index: usize) -> std::option::Option<&T> {
            self.items.get(index)
        }
    }
    
    let mut container: VecContainer<i32> = VecContainer::new();
    container.add(1);
    container.add(2);
    container.add(3);
    println!("Container[1]: {:?}", container.get(1));
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn largest<T: PartialOrd>(list: &[T]) -> &T {
        let mut largest = &list[0];
        for item in list {
            if item > largest {
                largest = item;
            }
        }
        largest
    }
    
    struct Point<T> {
        x: T,
        y: T,
    }
    
    #[test]
    fn test_generic_function() {
        let numbers = vec![1, 2, 3, 4, 5];
        assert_eq!(*largest(&numbers), 5);
        
        let chars = vec!['a', 'b', 'c'];
        assert_eq!(*largest(&chars), 'c');
    }
    
    #[test]
    fn test_generic_struct() {
        let p = Point { x: 10, y: 20 };
        assert_eq!(p.x, 10);
        assert_eq!(p.y, 20);
        
        let q: Point<f64> = Point { x: 1.5, y: 2.5 };
        assert!((q.x - 1.5).abs() < 0.001);
    }
}