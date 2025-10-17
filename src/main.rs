use std::io;

fn main() {
    println!("Welcome to my Fibonacci calculator!");

    println!("\n Please enter the number to get Fib series for: ");

    let mut inputVal = String::new();

    io::stdin().read_line(&mut inputVal).expect("Error occured");

    let n = inputVal.trim().parse().expect("Failed to convert input value to numbers");

    let result = fibonacci(n);

    println!("{:?}", result)
}

fn fibonacci(n: u32) -> Vec<u32> {
    let mut values = Vec::new();

    let mut init_count = 0;

    while init_count <= n {
        if init_count < 2 {
            values.push(init_count);
        } else {
            let minus2 = (init_count - 2) as usize;
            let minus1 = (init_count - 1) as usize;

            println!("Minus 2 is {}  minus 1 is {}", minus2, minus1);
            let result = values[minus1] + values[minus2];

            println!("Result is this {}", result);
            values.push(result);
        }
        init_count += 1;
    }

    println!("{}", values[0]);
    values
}

// values all together
// let result = values
//     .iter()
//     .copied()
//     .reduce(|a, b| a + b);

// if let Some(sum) = result {
//     sum
// } else {
//     0
// }
