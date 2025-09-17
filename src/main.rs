struct Solution;
impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        let mut num:i32 = 0;
        let mut prev:i32 = 0;
        let value = |i | match i {
                'I' => 1,
                'V' => 5,
                'X' => 10,
                'L' => 50,
                'C' => 100,
                'D' => 500,
                'M' => 1000,
                other => 0
            };
        for i in s.chars() {
            let curr:i32 = value(i);
            if curr > prev {
                num += curr - 2*prev;
            }
            else{
                num += curr;
            }
            prev = curr;
        }
        return num;
    }
}
fn main() {
    println!("{}", Solution::roman_to_int(String::from("MCMXCIV")));
}
