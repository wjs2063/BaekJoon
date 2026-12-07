use std::io;




fn main(){
    let mut a = String::new();
    let mut b = String::new();
    io::stdin().read_line(&mut a).unwrap();
    io::stdin().read_line(&mut b).unwrap();

    a = a.trim().to_string();
    b = b.trim().to_string();
    // a = a.trim().parse().unwrap();
    // b = b.trim().parse().unwrap();
    //
    // println!("Result: {}",a);
    // println!("Result: {}",b);

    // a * b 에서 a 문자열의 역순으로 돌아가고 b 의 문자열도 역순으로 가되 10^n 형태로 가면될듯?

    let len_a = a.len();
    let len_b = b.len();

    for ch in b.chars().rev(){
        let digit = ch.to_digit(10).unwrap() as i32;
        println!("{}",a.parse::<i32>().unwrap() * digit);
    }

    println!("{}",a.parse::<i32>().unwrap() * b.parse::<i32>().unwrap());




}