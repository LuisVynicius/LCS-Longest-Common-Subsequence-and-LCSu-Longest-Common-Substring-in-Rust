use std::cmp::Ordering::Less;

fn main() {
    let text_01: String = "Frost".to_lowercase();
    let text_02: String = "Florest".to_lowercase();

    let lc_string: u8 = longest_common_substring(&text_01, &text_02);
    let lc_sequence: u8 = longest_common_subsequence(&text_01, &text_02);
    println!("Text 01: {text_01}\nText 02: {text_02}\n");
    println!("Longest common substring: {lc_string}");
    println!("Longest common subsequence: {lc_sequence}");
}

fn longest_common_substring(text_01: &String, text_02: &String) -> u8 {
    let mut vec: Vec<Vec<u8>> = vec![vec![0; text_01.len() + 1]; text_02.len() + 1];

    for i in 1..vec.len() {
        for j in 1..vec[i].len() {
            if text_01.chars().nth(j - 1) == text_02.chars().nth(i - 1) {
                vec[i][j] = vec[i - 1][j - 1] + 1;
            }
        }
    }

    result_from_vec(vec)
}

fn longest_common_subsequence(text_01: &String, text_02: &String) -> u8 {
    let mut vec: Vec<Vec<u8>> = vec![vec![0; text_01.len() + 1]; text_02.len() + 1];

    for i in 1..vec.len() {
        for j in 1..vec[i].len() {
            if text_01.chars().nth(j - 1) == text_02.chars().nth(i - 1) {
                vec[i][j] = vec[i - 1][j - 1] + 1;
            } else {
                let left: u8 = vec[i][j - 1];
                let up: u8 = vec[i - 1][j];

                match left.cmp(&up) {
                    Less => vec[i][j] = vec[i - 1][j],
                    _ => vec[i][j] = vec[i][j - 1],
                }
            }
        }
    }

    result_from_vec(vec)
}

fn result_from_vec(vec: Vec<Vec<u8>>) -> u8 {
    let mut result = 0;

    for i in vec {
        for j in i {
            if j > result {
                result = j;
            }
        }
    }

    result
}