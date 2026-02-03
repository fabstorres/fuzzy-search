use std::{env, fs};

fn main() {
    let args : Vec<String> = env::args().collect();
    let pattern = args.get(1).expect("Expected a pattern or file path");
    let entries = fs::read_dir(".").expect("Could not open the file path");

    let files :Vec<String> = entries.filter_map(Result::ok).filter(|entry| entry.path().is_file()).filter(|path| {
        let binding = path.path();
        let path_str = binding.to_string_lossy();
        path_str.contains(pattern) || path_str.ends_with(pattern)
    }).map(|entry| entry.path().as_os_str().to_string_lossy().to_string()).collect();

    println!("{}", files.join("\n"));
}
