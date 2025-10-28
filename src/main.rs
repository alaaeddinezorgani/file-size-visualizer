use std::env;
use std::fs;
// use std::path::Path;

fn main() -> std::io::Result<()> {
    // get diretory path or use current directory
    let args: Vec<String> = env::args().collect();
    let dir = if args.len() > 1 {
        &args[1]
    } else {
        "."
    };

    let entries = fs::read_dir(dir)?;
    let mut files = Vec::new();

    // collecting information
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let metadata = fs::metadata(&path)?;

        if metadata.is_file() {
            let size = metadata.len();
            files.push((path, size));
        }
    }

    // finding the largest file to use as a bar scaling reference
    let max_size = files.iter().map(|(_, s)| *s).max().unwrap_or(1);

    println!("{:<20} {:<20} {}", "Name", "Size", "Bar");
    println!("{}", "-".repeat(60));

    for (path, size) in &files {
        let name = path.file_name().unwrap().to_string_lossy();
        let kb = (*size as f64) / 1024.0;
        let bar_len = ((*size as f64 / max_size as f64) * 20.0).ceil() as usize;
        let bar = "█".repeat(bar_len.max(1));
        println!("{:<20} {:>6.1} KB   {}", name, kb, bar);
    }

    Ok(())
}
