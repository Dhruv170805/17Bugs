use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Result of offline spell & personal-lexicon normalization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedPrompt {
    pub original: String,
    pub normalized: String,
    pub replacements: Vec<(String, String)>,
}

/// Computes optimal string alignment (restricted Damerau-Levenshtein) distance.
/// Handles insertions, deletions, substitutions, and adjacent transpositions.
pub fn damerau_levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let n = a_chars.len();
    let m = b_chars.len();
    let mut dp = vec![vec![0usize; m + 1]; n + 1];

    for (i, row) in dp.iter_mut().enumerate().take(n + 1) {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(m + 1) {
        *cell = j;
    }

    for i in 1..=n {
        for j in 1..=m {
            let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            let del = dp[i - 1][j] + 1;
            let ins = dp[i][j - 1] + 1;
            let sub = dp[i - 1][j - 1] + cost;
            let mut best = del.min(ins).min(sub);

            if i > 1
                && j > 1
                && a_chars[i - 1] == b_chars[j - 2]
                && a_chars[i - 2] == b_chars[j - 1]
            {
                best = best.min(dp[i - 2][j - 2] + 1);
            }
            dp[i][j] = best;
        }
    }
    dp[n][m]
}

/// Normalizes plain-text words using the user's confirmed personal lexicon while
/// shielding inline backtick code spans (e.g., `` `desing_token` ``) untouched.
pub fn normalize_with_lexicon(
    input: &str,
    lexicon: &BTreeMap<String, String>,
) -> NormalizedPrompt {
    let mut normalized = String::with_capacity(input.len());
    let mut replacements = Vec::new();
    let mut in_code = false;
    let mut buf = String::new();

    let flush_word = |word: &str, out: &mut String, reps: &mut Vec<(String, String)>| {
        if word.is_empty() {
            return;
        }
        let lower = word.to_ascii_lowercase();
        if let Some(target) = lexicon.get(&lower) {
            if lower != target.to_ascii_lowercase() {
                reps.push((word.to_string(), target.clone()));
            }
            out.push_str(target);
        } else {
            out.push_str(word);
        }
    };

    for ch in input.chars() {
        if ch == '`' {
            flush_word(&buf, &mut normalized, &mut replacements);
            buf.clear();
            in_code = !in_code;
            normalized.push(ch);
            continue;
        }

        if in_code {
            normalized.push(ch);
            continue;
        }

        if ch.is_ascii_alphanumeric() {
            buf.push(ch);
        } else {
            flush_word(&buf, &mut normalized, &mut replacements);
            buf.clear();
            normalized.push(ch);
        }
    }
    flush_word(&buf, &mut normalized, &mut replacements);

    NormalizedPrompt {
        original: input.to_string(),
        normalized,
        replacements,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damerau_levenshtein_handles_transposition() {
        assert_eq!(damerau_levenshtein("teh", "the"), 1);
        assert_eq!(damerau_levenshtein("desing", "design"), 1);
        assert_eq!(damerau_levenshtein("rust", "rust"), 0);
    }

    #[test]
    fn normalizes_user_typos_while_shielding_backtick_code() {
        let mut lex = BTreeMap::new();
        lex.insert("desing".to_string(), "design".to_string());
        lex.insert("odegaprh".to_string(), "CodeGraph".to_string());

        let result = normalize_with_lexicon("fix desing and `desing` in odegaprh", &lex);
        assert_eq!(result.normalized, "fix design and `desing` in CodeGraph");
        assert_eq!(result.replacements.len(), 2);
    }
}
