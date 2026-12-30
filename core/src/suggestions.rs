//! Lightweight offline prefix suggestions (zero AI, zero network).

const BUILTIN_WORDS: &[&str] = &[
    "the", "that", "this", "there", "their", "they", "them", "then", "than", "thank", "thanks",
    "and", "are", "about", "after", "again", "all", "also", "always", "amazing", "android",
    "be", "been", "because", "before", "best", "better", "board", "build", "but",
    "can", "check", "clean", "clear", "clipboard", "code", "come", "concept", "cool", "could",
    "day", "design", "done", "down",
    "easy", "even", "every",
    "fast", "feel", "find", "first", "for", "from", "frosted",
    "get", "glass", "glassmorphism", "good", "great", "gboard",
    "have", "hello", "help", "here", "hey", "how",
    "into", "just",
    "keyboard", "know",
    "layout", "like", "local", "look", "looks", "love",
    "make", "message", "more", "most", "much",
    "need", "new", "next", "nice", "not", "now",
    "offline", "only", "open", "other", "our", "out", "over",
    "people", "pixel", "pixelboard", "please", "pretty", "privacy",
    "quick",
    "ready", "really", "right", "rust",
    "say", "search", "see", "send", "settings", "show", "simple", "smooth", "some", "still", "sure",
    "take", "text", "theme", "think", "time", "today", "together", "try", "type", "typing",
    "use", "using",
    "very",
    "want", "way", "well", "what", "when", "where", "which", "will", "with", "work", "works", "would",
    "you", "your",
];

/// Returns up to `limit` offline prefix-matching suggestions for the current word.
pub fn suggest_prefix(prefix: &str, limit: usize) -> Vec<&'static str> {
    if limit == 0 {
        return Vec::new();
    }
    let trimmed = prefix.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return vec!["I", "The", "Thanks"].into_iter().take(limit).collect();
    }
    let mut matches = Vec::with_capacity(limit);
    for &word in BUILTIN_WORDS {
        if word.starts_with(&trimmed) && word != trimmed {
            matches.push(word);
            if matches.len() >= limit {
                break;
            }
        }
    }
    matches
}
