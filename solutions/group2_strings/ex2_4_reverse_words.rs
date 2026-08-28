// 2.4 — Reverse Words in a String — reference solution

pub fn reverse_words(s: &str) -> String {
    s.split_whitespace().rev().collect::<Vec<&str>>().join(" ")
}

// Manual version: walk chars, build words yourself, then stitch them back
// together in reverse — no split_whitespace()/join() convenience.
// Flow: scan left to right, accumulating a `current` word; whenever you
// hit whitespace and `current` is non-empty, push it into `words` and
// reset. After the loop, flush any trailing word. Then join `words` in
// reverse order by hand.
pub fn reverse_words_manual(s: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();

    for c in s.chars() {
        if c.is_whitespace() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        words.push(current);
    }

    let mut result = String::new();
    for (i, word) in words.iter().rev().enumerate() {
        if i > 0 {
            result.push(' ');
        }
        result.push_str(word);
    }

    result
}

// Variation: reverse chars within each word, keep whitespace exactly as
// it is. Flow: split on ' ' (not split_whitespace, so runs of spaces are
// preserved as empty segments), reverse each segment's chars, rejoin
// with ' '.
pub fn reverse_each_word(s: &str) -> String {
    s.split(' ')
        .map(|word| word.chars().rev().collect::<String>())
        .collect::<Vec<String>>()
        .join(" ")
}
