use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Please guess the number");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please enter your guess");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Error reading the line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter number don't show");
                continue;
            }
        };

        println!("You guessed :{guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too large!"),
            Ordering::Equal => {
                println!("You guessed it ");
                break;
            }
        }
    }
}
