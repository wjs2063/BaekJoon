use std::io;



fn main(){
    let mut input_str = String::new();

    io::stdin().read_line(&mut input_str).unwrap();

    let v:Vec<&str> = input_str.split_whitespace().collect();
    let a:i128 = v[0].parse::<i128>().unwrap();
    let b:i128 = v[1].parse::<i128>().unwrap();
    let c:i128 = v[2].parse::<i128>().unwrap();

    println!("{}",(a +b) % c);
    println!("{}",((a % c) + (b % c) ) % c);
    println!("{}",(a * b) % c);
    println!("{}",((a % c) * (b % c)) % c);
}