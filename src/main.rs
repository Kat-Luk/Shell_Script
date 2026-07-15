use std::io::{self, Write};
pub mod shell_module;
use shell_module::commands::{ls, ls_l, cd_up, cd, pwd, write, cat, help, rm, rmdir, rm_r, mkdir, mkdir_p};
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Failed to read input");
        let parts: Vec<&str> = user_input.split_whitespace().collect();

        match parts.as_slice() {
            ["ls"] => ls(),
            ["ls", "-l"] => {
                if let Err(e) = ls_l() {
                    eprintln!("write: {}", e);
                }
            }
            ["cd", ".."] => cd_up(),
            ["cd", folder] => cd(folder.to_string()),
            ["pwd"] => pwd(),
            ["write", name] => {
                if let Err(e) = write(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["cat", name] => {
                if let Err(e) = cat(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["rm", name] => {
                if let Err(e) = rm(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["rmdir", name] => {
                if let Err(e) = rmdir(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["rm", "-r", name] => {
                if let Err(e) = rm_r(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["mkdir", name] => {
                if let Err(e) = mkdir(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["mkdir", "-p", name] => {
                if let Err(e) = mkdir_p(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["help"] => help(),
            [] => {}
            _ => println!("Invalid command. Try again.\n"),
        }
    
}
}
