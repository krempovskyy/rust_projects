use std::char;

fn main() {
    let word = String::from("autist");
    println!("{}", to_pig_latin(&word));
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' )
}

fn to_pig_latin(word: &str) -> String {
    let first_letter = word.chars().next();
    let without_first = &word[1..];

    if let Some(c) = first_letter {
        if is_vowel(c) {
            format!("{}-hay", word)
        } else {
            format!("{}-{}ay", without_first, c)
        }
    } else {
        format!("")  // пустая строка
    }
}