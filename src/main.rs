mod utils;
use std::{env, fs::{self, DirEntry}, path::PathBuf, thread::{self, JoinHandle}};

use crate::utils::damerau_levenshtein;

const MAX_DEPTH : u8 = 5;

fn main() {
    let args : Vec<String> = env::args().collect();
    let pattern = args.get(1).expect("Expected a pattern or file name").clone();
    let mut dir_stack : Vec<(PathBuf, u8)> = vec![(PathBuf::from("."), 0)];
    let mut files_stack : Vec<PathBuf> = Vec::new();
    while let Some((dir, depth)) = dir_stack.pop() {
        let entries = fs::read_dir(dir);
        if let Ok(entries) = entries {
            let (dir_folders, dir_files) : (Vec<DirEntry>, Vec<DirEntry>) = entries.filter_map(Result::ok).partition(|e| e.path().is_dir());
            if depth + 1 <= MAX_DEPTH {
                dir_stack.extend(dir_folders.iter().map(|d| (d.path(), depth + 1)));
            }
            files_stack.extend(dir_files.iter().map(|d| d.path()));
        } else { continue; }
    }

    let dl_handles: Vec<JoinHandle<(String, usize)>> = files_stack
        .into_iter()  // Use into_iter to take ownership
        .map(|path| {
            let pattern_clone = pattern.clone(); // Clone pattern for each thread
            thread::spawn(move || { // Use move to take ownership
                let path_str = path.to_string_lossy();
                (path_str.to_string(), damerau_levenshtein(&path_str, &pattern_clone))
            })
        })
        .collect();

    let mut results: Vec<(String, usize)> = dl_handles
        .into_iter()
        .filter_map(|handle| handle.join().ok())
        .collect();

    results.sort_by(|left, right| left.1.cmp(&right.1));
    println!("{:?}", &results[..results.len().min(5)])
}
