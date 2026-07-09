use std::fs;
use crate::shell_module::permission_helper::{is_readable, is_executable, last_modified};
use std::env::{self, set_current_dir};
use std::path::Path;

pub fn ls() {
    let mut paths: Vec<String> = fs::read_dir("./")
    .unwrap()
    .map(|x| x.unwrap().file_name().to_string_lossy().to_owned().to_string())
    .filter(|x| !x.starts_with('.'))
    .collect();
    paths.sort();
    for path in paths{
        println!("{}", path);
    }

}

pub fn ls_l() {
    let mut paths: Vec<String> = fs::read_dir("./")
    .unwrap()
    .map(|x| x.unwrap().file_name().to_string_lossy().to_owned().to_string())
    .filter(|x| !x.starts_with('.'))
    .collect();
    paths.sort();
    for path in paths {
        let metadata = fs::metadata(&path).expect("Error quering path");
        let file_type = metadata.file_type();
        let permissions = metadata.permissions();
        let file_size = metadata.len();

        if file_type.is_dir() {
            print!("d");
            if is_readable (&path, true) {
                print!("r");
            } else {
                print!("-");
            }
            if permissions.readonly() {
                print!("-");
            } else {
                print!("w");
            }
            print!("x");

            print!(" {} ", file_size);
            last_modified(&metadata);
            print!(" {}", path);
            println!();
        } else if file_type.is_file() {
            print!("-");
            if is_readable (&path, false) {
                print!("r");
            } else {
                print!("-");
            }
            if permissions.readonly() {
                print!("-");
            } else {
                print!("w");
            }
            if is_executable (&path) {
                print!("x");
            } else {
                print!("-");
            }
             print!(" {} ", file_size);
            last_modified(&metadata);
            print!(" {}", path);
            println!();
        }

    }
}

pub fn cd_up() {
    let path = Path::new("..");
    set_current_dir(&path);
}

pub fn cd(folder: String) {
    let path = Path::new(&folder);
    set_current_dir(&path);
}

pub fn pwd() {
    let path = env::current_dir().unwrap();
    println!("{}", path.display());
}

pub fn write(name: String) {
    
}