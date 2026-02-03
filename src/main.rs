mod utils;
use std::{env, fs::{self, DirEntry}, path::{PathBuf}};

use crate::utils::damerau_levenshtein;

const MAX_DEPTH : u8 = 5;

fn main() {
    let args : Vec<String> = env::args().collect();
    let pattern = args.get(1).expect("Expected a pattern or file name").as_str();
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

    // let files :Vec<String> = files_stack.iter().filter(|path| {
    //     let path_str = path.to_string_lossy();
    //     path_str.contains(pattern) || path_str.ends_with(pattern)
    // }).map(|entry| entry.as_path().as_os_str().to_string_lossy().to_string()).collect();

    // println!("{:}", files.join("\n"));

    let mut files: Vec<(String, usize)> = files_stack.iter().map(|path| {
        let path_str = path.to_string_lossy();
        (path_str.to_string(), damerau_levenshtein(&path_str, pattern))
    }).collect();

    files.sort_by(|left, right| left.1.cmp(&right.1));
    let top_5_files = &files[..files.len().min(5)];
    println!("{:?}", top_5_files);
}
