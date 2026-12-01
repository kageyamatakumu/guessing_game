use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number: u32 = rand::random_range(1..=100);
    let mut attempts: i32 = 0;

    println!("数を当ててね！");

    loop {
        println!("予想を入力してね:");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("読み取りに失敗しました");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("有効な数を入力してください！");
                continue;
            }
        };

        attempts += 1;

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("小さすぎ！"),
            Ordering::Greater => println!("大きすぎ！"),
            Ordering::Equal => {
                println!("正解！ 試行回数: {}", attempts);
                break;
            }
        }
    }
}
