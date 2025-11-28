use std::io;
use std::cmp::Ordering;
use rand::Rng;
mod struct_example;

#[allow(dead_code)]
fn main() {
    struct_example::example1();
}

#[allow(dead_code)]
fn string_example(){
    let  mut s1 =  String::from("hello");    
    let mut  s2 =  &mut s1;
    let s3 = &mut s2;
    println!("{s3}");
    println!("{s2}");
}



#[allow(dead_code)]
fn string_learn(){
    let  mut s1 =  String::from("hello");    
    let mut  s2 =  &mut s1;
    let s3 = &mut s2;
    println!("{s3}");
    println!("{s2}");
}
#[allow(dead_code)]
fn gives_ownership() -> String {     
    let some_string = String::from("yours"); 
    some_string                        
}
#[allow(dead_code)]
fn takes_and_gives_back(a_string: &String) -> &String {
    a_string 
}
#[allow(dead_code)]
fn guessing_number(){
    let value = rand::rng().random_range(0..20);
    loop{
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read a line");
        let guess: u32 = match guess.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            }; 
        println!("guessed number {guess}");
        match guess.cmp(&value){
            Ordering::Greater => println!("Too big"),
            Ordering::Less=>print!("Too Small"),
            Ordering::Equal=>{
                    println!("You win");
                    break;
        }
        }
    }
}