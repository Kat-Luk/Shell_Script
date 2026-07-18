use std::fs::{self, File, Metadata};
use chrono::{DateTime, Local};

pub fn is_readable(file_path: &String, is_dir: bool) -> bool{
    if is_dir {
        match fs::read_dir(file_path) {
            Ok(_file) => true,
            Err(_e) => false,
        }
    } else {
        match File::open(file_path) {
            Ok(_file) => true,
            Err(_e) => false,
        }
    }
}

pub fn is_executable(file_path: &String) -> bool {
    matches!(
        file_path.rsplit('.').next().map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("exe") | Some("bat") | Some("cmd") | Some("com") | Some("inf") | Some("ipa") | Some("osx") | Some("pif") | Some("run") | Some("wsh")
    )
}

pub fn last_modified(metadata: &Metadata) -> std::io::Result<()>{
    let modified = metadata.modified()?;
    let datetime: DateTime<Local> = modified.into();
    print!("{}", datetime.format("%b %d %H:%M"));
    Ok(())
}