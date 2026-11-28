use std::collections::HashSet;

/// produce common stats for a word
pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    // Get the lower case of input
    let word_lower = word.to_lowercase().clone();
    let mut word_chars: Vec<char> = word_lower.chars().collect();
    word_chars.sort_unstable();

    possible_anagrams
        .iter()
        .filter(|candidate| {
            let candidate_lower = candidate.to_lowercase();
            let mut candidate_chars: Vec<char> = candidate_lower.chars().collect();
            candidate_chars.sort_unstable();
            candidate_lower.len() == word_lower.len()
                && candidate_lower != word_lower
                && candidate_chars == word_chars
        })
        .copied()
        .collect()
}
