use std::cmp::Ordering;
use std::io; //standard lib, we invoque the input/output

use rand::prelude::*; //add the prelude of rand

fn main() { //main function
    println!("Guess the number!"); //macro for print in console

    let secret_number = rand::rng().random_range(1..=100); //rng is random number generator from start..=end

    //println!("The secrete number is: {secret_number}");

    loop{
        println!("Please input your guess.");

        let mut guess = String::new();
        //let creates a new variable
        //the variables are unmutable by default, they won't change their value
        //we use mut to allow us to change the variable value

        //new is an associated function of string type. Here is a new empty string

        //line has created a mutable variable that is currently bound to a new, empty instance of a String

        io::stdin() //handle user input
            .read_line(&mut guess) //get input from user, ande we tell where we store the input. & is a reference
            .expect("Failed to read line"); //handle possible error. without it, we get a warning while compiling

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue, //_ catch all values
        }; //ignores non number and let us continue playing the game without crashing it

        // .trim eliminates spaces and new lines
        // .parse converts string to another type

        println!("You guessed: {guess}"); //print the variable (like .format on python)

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"), //guess is smaller than secret_number
            Ordering::Greater => println!("Too big!"), //guess is greater than secret_number
            Ordering::Equal => { //guess is equal to secret_number
                println!("You win!");
                break; //break the loop
            }
        }
    }
}
