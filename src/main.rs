fn main() {
    let resultado: bool = is_even(7);
    println!("{}", resultado);

    let arr = [1, 2, 3, 4];

    let soma = sum_arr(&arr);
    println!("{}", soma);
}

pub fn is_even(num: u8) -> bool {
    let digit: u8 = num % 2;
    digit == 0
}

pub fn sum_arr(arr: &[i32]) -> i32 {
    let mut sum = 0;

    for &v in arr {
        sum += v;
    }

    sum
}
