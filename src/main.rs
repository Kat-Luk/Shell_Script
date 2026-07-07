use std::io::{self, Write};
pub mod shell_module;
use shell_module::commands::{ls, ls_l, cd_up, cd};
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Failed to read input");
        let parts: Vec<&str> = user_input.split_whitespace().collect();


        match parts.as_slice() {
            ["ls"] => ls(),
            ["ls", "-l"] => ls_l(),
            ["cd", ".."] => cd_up(),
            ["cd", folder] => cd(folder.to_string()),
            ["pwd"] => {}
            ["write"] => {}
            ["help"] => {}
            [] => {}                      // empty input: just re-prompt
            _ => println!("Invalid command. Try again.\n"),
        }
    
}
}
