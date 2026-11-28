use std::collections::HashSet;
use unicode_segmentation::UnicodeSegmentation;

/// produce common stats for a word
pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    // Get the lower case of input
    let input_lower = word.to_lowercase().clone();
    let mut input_chars: Vec<&str> = input_lower.graphemes(true).collect::<Vec<&str>>();
    let input_len = &input_chars.len();
    input_chars.sort();
    let mut matches = HashSet::new();

    // Loop through possabilities
    for w in possible_anagrams {
        let w_lower = w.to_lowercase();
        let mut w_chars: Vec<&str> = w_lower.graphemes(true).collect::<Vec<&str>>();
        let w_len = w_chars.len();

        // Guard against length difference
        if &w_len != input_len {
            continue;
        }

        // Guard against same word
        if w_lower == input_lower {
            continue;
        }

        w_chars.sort();

        if input_chars == w_chars {
            matches.insert(w.clone());
        }
    }
    matches
}
