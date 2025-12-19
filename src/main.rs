mod board;

pub fn main() {
    let arr: [i8; 9] = [-1; 9];
    for i in 0..arr.len() {
        let ding = arr[i];
        println!("{ding}");
    }
}
