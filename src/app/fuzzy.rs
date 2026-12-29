//! Fuzzy subsequence matching for the command palette: every query
//! character must appear in the text in order, and the score prefers the
//! alignment a person meant — word starts and unbroken runs over letters
//! picked up along the way.
//!
//! The alignment is OPTIMAL (dynamic programming, `query x text`), not
//! greedy: a leftmost match of `st` in "last stop" lands inside "last",
//! which both ranks and underlines the wrong letters. Command lists are
//! tens of short names, so the quadratic cost is not a concern.

/// One match: higher `score` is better; `at` holds the byte offset of
/// each matched character in the text, ascending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FuzzyMatch {
    pub score: i32,
    pub at: Vec<usize>,
}

const WORD_START: i32 = 9;
const CONSECUTIVE: i32 = 6;
/// Cap on the cost of characters skipped before the first match, so a
/// long prefix cannot bury an exact word.
const LEAD_CAP: i32 = 4;

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Match `query` (case-insensitive, whitespace ignored) against `text`.
/// `None` = not a subsequence. An empty query matches with score 0.
pub(crate) fn fuzzy_match(query: &str, text: &str) -> Option<FuzzyMatch> {
    let q: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(fold)
        .collect();
    if q.is_empty() {
        return Some(FuzzyMatch {
            score: 0,
            at: Vec::new(),
        });
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let n = chars.len();
    let bonus = |j: usize| -> i32 {
        let c = chars[j].1;
        let Some(prev) = j.checked_sub(1).map(|p| chars[p].1) else {
            return WORD_START;
        };
        let camel = prev.is_lowercase() && c.is_uppercase();
        if (c.is_alphanumeric() && !prev.is_alphanumeric()) || camel {
            WORD_START
        } else {
            0
        }
    };

    // `row[j]`: best score with the current query char placed AT j.
    // `from[i][j]`: where query char i-1 sat on that best path.
    let mut from: Vec<Vec<usize>> = Vec::with_capacity(q.len());
    let mut row: Vec<Option<i32>> = Vec::new();
    for (i, &qc) in q.iter().enumerate() {
        let mut next = vec![None; n];
        let mut parents = vec![0usize; n];
        // Best earlier placement leaving a gap, gap cost folded in as
        // `score + position` so one running maximum serves every j.
        let mut gapped: Option<(i32, usize)> = None;
        for j in 0..n {
            if i > 0 && j >= 2 {
                if let Some(s) = row[j - 2] {
                    let key = s + (j - 2) as i32;
                    if gapped.is_none_or(|(best, _)| key > best) {
                        gapped = Some((key, j - 2));
                    }
                }
            }
            if fold(chars[j].1) != qc {
                continue;
            }
            let base = if i == 0 {
                Some((-(j as i32).min(LEAD_CAP), 0))
            } else {
                let run = (j >= 1)
                    .then(|| row[j - 1])
                    .flatten()
                    .map(|s| (s + CONSECUTIVE, j - 1));
                let gap = gapped.map(|(key, k)| (key - j as i32 + 1, k));
                match (run, gap) {
                    (Some(r), Some(g)) => Some(if g.0 > r.0 { g } else { r }),
                    (r, g) => r.or(g),
                }
            };
            if let Some((s, parent)) = base {
                next[j] = Some(s + bonus(j));
                parents[j] = parent;
            }
        }
        row = next;
        from.push(parents);
    }

    // Earliest best end: ties read left to right.
    let (mut j, score) = row
        .iter()
        .enumerate()
        .filter_map(|(j, s)| s.map(|s| (j, s)))
        .min_by_key(|&(j, s)| (-s, j))?;
    let mut at = vec![0; q.len()];
    for i in (0..q.len()).rev() {
        at[i] = chars[j].0;
        j = from[i][j];
    }
    Some(FuzzyMatch { score, at })
}

/// Indices of `texts` matching `query`, best first. Ties go to the
/// shorter text, then to the original order; an empty query keeps the
/// original order outright.
pub(crate) fn fuzzy_rank<'a>(query: &str, texts: impl Iterator<Item = &'a str>) -> Vec<usize> {
    let mut hits: Vec<(i32, usize, usize)> = texts
        .enumerate()
        .filter_map(|(i, t)| {
            let m = fuzzy_match(query, t)?;
            let len = if m.at.is_empty() {
                0
            } else {
                t.chars().count()
            };
            Some((-m.score, len, i))
        })
        .collect();
    hits.sort_unstable();
    hits.into_iter().map(|(_, _, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters(q: &str, t: &str) -> String {
        let m = fuzzy_match(q, t).expect("match");
        m.at.iter()
            .map(|&i| t[i..].chars().next().unwrap())
            .collect()
    }

    #[test]
    fn needs_an_ordered_case_insensitive_subsequence() {
        assert_eq!(letters("SF", "save file"), "sf");
        assert!(fuzzy_match("fs", "save file").is_none(), "order matters");
        assert!(fuzzy_match("savex", "save").is_none());
        assert!(fuzzy_match("a", "").is_none());
        assert_eq!(letters("save file", "save.file"), "savefile");
        assert!(fuzzy_match("  ", "x").unwrap().at.is_empty());
    }

    #[test]
    fn alignment_prefers_word_starts_and_runs_over_the_leftmost_letters() {
        // Leftmost `st` is inside "last"; the word start wins.
        assert_eq!(fuzzy_match("st", "last stop").unwrap().at, vec![5, 6]);
        assert_eq!(
            fuzzy_match("gd", "toggle grid dark").unwrap().at,
            vec![7, 12]
        );
        assert_eq!(fuzzy_match("oF", "infoOpenFile").unwrap().at, vec![4, 8]);
        // Offsets are BYTES, so they index multibyte labels safely.
        assert_eq!(fuzzy_match("b", "é b").unwrap().at, vec![3]);
    }

    #[test]
    fn ranking_puts_the_meant_command_first() {
        let names = [
            "Close other tabs",
            "Copy path",
            "Toggle theme",
            "Tab: close",
        ];
        let ranked = |q: &str| fuzzy_rank(q, names.iter().copied());
        assert_eq!(ranked(""), vec![0, 1, 2, 3], "no query, original order");
        assert_eq!(ranked("tt")[0], 2);
        assert_eq!(ranked("cp"), vec![1]);
        assert_eq!(ranked("close")[0], 0, "a prefix beats a later word");
        assert!(ranked("zzz").is_empty());
    }
}
