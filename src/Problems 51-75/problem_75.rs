// https://projecteuler.net/problem=75
use std::time::Instant;
use std::collections::HashMap;
fn main()   {
    let start = Instant::now();
    let mut seen: HashMap<u64, u64> = HashMap::new();
    let mut m = 2;
    let mut n = 1;
    // Case n == 1
    if n == 1 {
        for m in (2..).step_by(2) {
            let a = (m * m) - (n * n);
            let b = 2 * m * n;
            let c = (m * m) + (n * n);
            let length = a + b + c;
            if length <= 1_500_000 {
                *seen.entry(length).or_insert(0) += 1;
            } else {
                break
            }
            for multiply in 2.. {
                let new_a = a * multiply;
                let new_b = b * multiply;
                let new_c = c * multiply;
                let new_length = new_a + new_b + new_c;
                if new_length <= 1_500_000 {
                    *seen.entry(new_length).or_insert(0) += 1;
                } else {
                    break
                }
            }
        }
    }
    n += 1;
    m += 1;
    loop {
        loop {
            if (m % 2 == 0) ^ (n % 2 == 0) {
                if is_coprime(m, n) {
                    let a = (m * m) - (n * n);
                    let b = 2 * m * n;
                    let c = (m * m) + (n * n);
                    let length = a + b + c;
                    if length <= 1_500_000 {
                        *seen.entry(length).or_insert(0) += 1;
                    } else {
                        break
                    }
                    for multiply in 2.. {
                        let new_a = a * multiply;
                        let new_b = b * multiply;
                        let new_c = c * multiply;
                        let new_length = new_a + new_b + new_c;
                        if new_length <= 1_500_000 {
                            *seen.entry(new_length).or_insert(0) += 1;
                        } else {
                            break
                        }
                    }
                }
            }
            m += 1;
        }
        n += 1;
        m = n + 1;
        let a = (m * m) - (n * n);
        let b = 2 * m * n;
        let c = (m * m) + (n * n);
        let length = a + b + c;
        if length > 1_500_000 {
            break
        }
    }
    let mut counter = 0;
    for (_, value) in &seen {
        if value == &1 {
            counter += 1;
        }
    }
    println!("{}", counter);
    let end = start.elapsed().as_millis();
    println!("Duration {}ms", end);
}

fn is_coprime(a: u64, b: u64) -> bool   {
    let mut a = a;
    let mut b = b;
    let mut r = a % b;
    while r != 0 {
        let temp = r;
        a = b;
        b = r;
        r = a % b;
        if r == 0 {
            if temp == 1 {
                return true
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_is_coprime() {
        assert!(is_coprime(3, 2));
        assert!(!is_coprime(1071,462));
        assert!(is_coprime(143, 256));
        assert!(is_coprime(10000000, 53));
        assert!(!is_coprime(45, 25));
    }
}

