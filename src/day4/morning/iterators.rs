pub fn run() {
    println!("\n--- Iterators Exercises ---");
    
    let v1 = vec![1, 2, 3];
    let v1_iter = v1.iter();
    for val in v1_iter {
        println!("Got: {}", val);
    }
    
    let v2 = vec![1, 2, 3];
    let total: i32 = v2.iter().sum();
    println!("Sum: {}", total);
    
    let v3 = vec![1, 2, 3];
    let doubled: Vec<i32> = v3.iter().map(|x| x * 2).collect();
    println!("Doubled: {:?}", doubled);
    
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let evens: Vec<i32> = numbers.iter().filter(|&&x| x % 2 == 0).cloned().collect();
    println!("Evens: {:?}", evens);
    
    let words = vec!["hello", "world", "rust"];
    let lengths: Vec<usize> = words.iter().map(|s| s.len()).collect();
    println!("Word lengths: {:?}", lengths);
    
    struct Counter {
        count: u32,
    }
    
    impl Counter {
        fn new() -> Counter {
            Counter { count: 0 }
        }
    }
    
    impl Iterator for Counter {
        type Item = u32;
        
        fn next(&mut self) -> Option<Self::Item> {
            self.count += 1;
            if self.count < 6 {
                Some(self.count)
            } else {
                None
            }
        }
    }
    
    let counter = Counter::new();
    for num in counter {
        println!("Counter: {}", num);
    }
    
    let sum: u32 = Counter::new().zip(Counter::new().skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("Filtered sum: {}", sum);
    
    let v = vec![1, 2, 3, 4, 5];
    let mut iter = v.iter();
    println!("Next: {:?}", iter.next());
    println!("Next: {:?}", iter.next());
    println!("Remaining: {:?}", iter.collect::<Vec<_>>());
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_iterator_sum() {
        let v = vec![1, 2, 3, 4, 5];
        let sum: i32 = v.iter().sum();
        assert_eq!(sum, 15);
    }
    
    #[test]
    fn test_iterator_map() {
        let v = vec![1, 2, 3];
        let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
        assert_eq!(doubled, vec![2, 4, 6]);
    }
    
    #[test]
    fn test_iterator_filter() {
        let v = vec![1, 2, 3, 4, 5, 6];
        let evens: Vec<i32> = v.iter().filter(|&&x| x % 2 == 0).cloned().collect();
        assert_eq!(evens, vec![2, 4, 6]);
    }
}