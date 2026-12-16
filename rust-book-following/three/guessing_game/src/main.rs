use std::io;
// stands for: 
// std = standard library: the shipped library of functions and methods and things that rust comes packaged with.
// io = in and out.


use rand::Rng;

fn main() {
// fn defines function. 
// main is name
// () is parameters. 
// {} is the function elements.


    //lets define the RNG number 
    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("your line is this: {secret_number}");

    println!("guess the number!");

    println!("please inpurt your guess! RIGHT NOW!");

    let mut guess = String::new();
    // let is how to define a variable. currently no specific type defined 
    // mut make the variable mutable; you can change it after its made. by default, all variables are immutable; basically CONSTANTS

    io::stdin()
        .read_line(&mut guess)
        .expect("failed to read line");


    println!("you guess... {guess}");
}
