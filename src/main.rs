use std::io; 
use rand::Rng; 

fn main() {
   println!("Guess the number"); 

   let secret_number= rand::rng().random_range(1..101); 
   println!("secret_number is {}",secret_number); 
   println!("type of secret_number is {}",std::any::type_name_of_val(&secret_number));
   let mut user_guess = String::new();  
     
    println!("Enter number:");
   

    io::stdin()
     .read_line(&mut user_guess)
     .expect("unable to read the line "); 

    match user_guess.trim().parse::<i32>(){
        Ok(num) =>println!("you entered {}",num), 
        Err(_) =>println!("Please enter a valid integer")

    } 

    let guessed_number = user_guess.trim().parse().unwrap();
    
    if  secret_number == guessed_number {
        println!("congratulation you won ");
    }else{
        println!("you lost your guess is {} and system guess is {}",guessed_number,secret_number)
    }
}
