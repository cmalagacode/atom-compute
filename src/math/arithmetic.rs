use std::ops::Sub;
use std::ops::Add;
use std::ops::Mul;
use std::ops::Div;

#[allow(dead_code)]
pub fn add<T: Add<Output = T>>(x: T, y: T) -> T {
    x + y
}

#[allow(dead_code)]
pub fn subtract<T: Sub<Output = T>> (x: T, y: T) -> T {
    x - y
}

#[allow(dead_code)]
pub fn multiply<T: Mul<Output = T>> (x: T, y: T) -> T {
    x * y
}

#[allow(dead_code)]
pub fn division<T: Div<Output = T> + Default + PartialEq>(x: T, y: T) -> Option<T> {
    (y != T::default()).then(|| x / y)
}

#[cfg(test)]
mod arith_test {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(10, 10), 20);
    }
    #[test]
    fn test_subtract() {
        assert_eq!(subtract(20, 10), 10);
    }
    #[test]
    fn test_multiply() {
        assert_eq!(multiply(10, 10), 100);
    }
    #[test]
    fn test_division() {
        assert_eq!(division(10, 2), Some(5));
    }
}