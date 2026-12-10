use super::arithmetic;

#[allow(dead_code)]
pub fn calc_area_square(a: i32) -> i32 {
    arithmetic::multiply(a, a)
}

#[allow(dead_code)]
pub fn calc_area_rectangle(x: i32, y: i32) -> i32 {
    arithmetic::multiply(x, y)
}

#[allow(dead_code)]
pub fn calc_perimeter_triangle(a: i32, b: i32, c: i32) -> i32 {
    arithmetic::add(arithmetic::add(a, b), c)
}

#[cfg(test)]
mod geometry_test {
    use super::*;

    #[test]
    fn test_calc_area_square() {
        assert_eq!(calc_area_square(10), 100);
    }

    #[test]
    fn test_calc_area_rectangle() {
        assert_eq!(calc_area_rectangle(5, 5), 25);
    }

    #[test]
    fn test_calc_perimeter_triangle() {
        assert_eq!(calc_perimeter_triangle(7, 7, 5), 19)
    }
}