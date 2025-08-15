use std::collections::HashMap;

fn main() {
    let mut count: HashMap<char, i32> = HashMap::new();

    let mut input = String::new();

    for (i, arg) in std::env::args().enumerate() {
        if i > 0 {
            input = format!("{}{}", input, arg);
        }
    }
    let char_vec: Vec<char> = input.chars().collect();
    for c in char_vec {
        *count.entry(c).or_insert(0) += 1;
    }
    //    println!("{:?} characters.",count.len());

    println!(
        "{}",
        if count.len() == 0 {
            format!(
                "Usage: {} text_with N characters... (Will count N unique chrs without spaces)",
                &std::env::current_exe()
                    .expect("PROBLEM")
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
            )
        } else {
            format!("{} characters.", count.len())
        }
    );
}
