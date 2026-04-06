use rand::Rng;
use std::io;

pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        Guess { value }
    }

    pub fn ask_guess() -> bool {
        println!("Please input your guess.");

        let mut guess = String::new();
        let secret_number = rand::thread_rng().gen_range(1..=100);

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: Guess = Guess::new(guess.trim().parse().expect("Please type a number!"));
        if guess.value == secret_number {
            println!("You guessed it!");
        } else if guess.value < secret_number {
            println!("Too small!");
        } else {
            println!("Too big!");
        }
        return true;
    }
}
