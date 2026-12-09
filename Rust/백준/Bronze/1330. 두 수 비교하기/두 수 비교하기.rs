use std::io;

fn main(){


    let mut input_string = String::new();
    io::stdin().read_line(&mut input_string);
    let input_vector:Vec<i32> = input_string.trim().split_whitespace().map(|x| x.parse::<i32>().unwrap()).collect();
    let a = &input_vector[0];
    let b = &input_vector[1];

    if a > b {
        println!(">");
    }
    else if a < b {
        println!("<");
    }
    else{
        println!("==");
    }
}