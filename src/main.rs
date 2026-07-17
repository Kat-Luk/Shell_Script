use std::io::{self, Write};
pub mod shell_module;
use shell_module::commands::{ls, ls_l, cd, pwd, write, cat, help, rm, rmdir, rm_r, mkdir, mkdir_p};
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Failed to read input");
        let parts: Vec<&str> = user_input.split_whitespace().collect();

        match parts.as_slice() {
            ["ls"] => {
                if let Err(e) = ls() {
                    eprintln!("ls: {}", e);
                }
            }
            ["ls", "-l"] => {
                if let Err(e) = ls_l() {
                    eprintln!("ls -l: {}", e);
                }
            }
            ["cd", folder] => {
                if let Err(e) = cd(folder.to_string()) {
                    eprintln!("cd: {}", e);
                }
            }
            ["pwd"] => pwd(),
            ["write", name] => {
                if let Err(e) = write(name.to_string()) {
                    eprintln!("write: {}", e);
                }
            }
            ["cat", name] => {
                if let Err(e) = cat(name.to_string()) {
                    eprintln!("cat: {}", e);
                }
            }
            ["rm", name] => {
                if let Err(e) = rm(name.to_string()) {
                    eprintln!("rm: {}", e);
                }
            }
            ["rmdir", name] => {
                if let Err(e) = rmdir(name.to_string()) {
                    eprintln!("rmdir: {}", e);
                }
            }
            ["rm", "-r", name] => {
                if let Err(e) = rm_r(name.to_string()) {
                    eprintln!("rm -r: {}", e);
                }
            }
            ["mkdir", name] => {
                if let Err(e) = mkdir(name.to_string()) {
                    eprintln!("mkdir: {}", e);
                }
            }
            ["mkdir", "-p", name] => {
                if let Err(e) = mkdir_p(name.to_string()) {
                    eprintln!("mkdir -p: {}", e);
                }
            }
            ["help"] => help(),
            [] => {}
            _ => println!("Invalid command. Try again.\n"),
        }
    
}
}
