use std::io;

fn main(){

    let mut input_string = String::new();

    io::stdin().read_line(&mut input_string);

    let input_vector : Vec<i64> = input_string.trim().split_whitespace().map(|x| x.parse::<i64>().unwrap()).collect();

    println!("{}",input_vector[0] + input_vector[1] + input_vector[2]);

}