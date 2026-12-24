// A prime number is a whole number greater than 1 with exactly two divisors: 1 and itself.
// For example, 2 is a prime number because it is only divisible by 1 and 2.
// In contrast, 4 is not prime since it is divisible by 1, 2 and 4.

// Rewrite sumPrimes so it returns the sum of all prime numbers that are less than or equal to num.

#[allow(dead_code)]
#[allow(unused_variables)]
fn sum_primes(num: i64) -> i64 {
    (2..=num).filter(|&n| is_prime(n)).sum()
}

fn is_prime(n: i64) -> bool {
    (2..=(n as f64).sqrt() as i64).all(|i| n % i != 0)
}

fn solution1(num: i64) -> i64 {
    let mut res: i64 = 0;
    let mut count: i64 = 1;
    let mut primes: Vec<i64> = Vec::new();

    while count < num {
        count += 1;
        let is_prime: bool = !primes.iter().any(|&element| count % element == 0);
        println!("count: {count}, is_prime: {is_prime}");
        if is_prime {
            primes.push(count);
        }
    }

    println!("primes: {:?}", primes);
    res = primes.iter().sum();
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(sum_primes(10), 17); // 2 + 3 + 5 + 7 = 17
    }

    #[test]
    fn test2() {
        assert_eq!(sum_primes(977), 73156);
    }
}
