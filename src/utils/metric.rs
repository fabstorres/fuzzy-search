use std::{cmp::min, collections::HashMap};

pub fn damerau_levenshtein(source: &str, target: &str) -> usize {
    let source_chars: Vec<char> = source.chars().collect();
    let target_chars: Vec<char> = target.chars().collect();

    let source_len = source_chars.len();
    let target_len = target_chars.len();

    if source_len == 0 {
        return target_len;
    }
    if target_len == 0 {
        return source_len;
    }


    let mut da: HashMap<char, usize> = HashMap::new();

    let max_dist = source_len + target_len;

    let mut h = vec![vec![max_dist; target_len + 2]; source_len + 2];

    h[0][0] = max_dist;

    for i in 0..=source_len {
        h[i + 1][0] = max_dist;
        h[i + 1][1] = i;
    }

    for j in 0..=target_len {
        h[0][j + 1] = max_dist;
        h[1][j + 1] = j;
    }

    for i in 1..=source_len {
        let mut db = 0;
        
        for j in 1..=target_len {
            let k = *da.get(&target_chars[j - 1]).unwrap_or(&0);
            let l = db;

            let cost = if source_chars[i - 1] == target_chars[j - 1] {
                db = j;
                0
            } else {
                1
            };

            h[i + 1][j + 1] = min(
                min(
                    h[i][j] + cost,
                    h[i + 1][j] + 1
                ),
                min(
                    h[i][j + 1] + 1,
                    h[k][l] + (i - k - 1) + 1 + (j - l - 1)
                )
            );
        }

        da.insert(source_chars[i - 1], i);
    }


    h[source_len + 1][target_len + 1]
}