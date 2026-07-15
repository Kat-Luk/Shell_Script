use std::fs::{self, OpenOptions, create_dir, create_dir_all, remove_dir, remove_dir_all, remove_file};
use std::io::{self, Write};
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

pub fn ls_l() -> io::Result<()> {
    let mut paths: Vec<String> = fs::read_dir("./")
    .unwrap()
    .map(|x| x.unwrap().file_name().to_string_lossy().to_owned().to_string())
    .filter(|x| !x.starts_with('.'))
    .collect();
    paths.sort();
    for path in paths {
        let metadata = fs::metadata(&path)?;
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
    Ok(())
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

pub fn write(name: String) -> io::Result<()>{
    let mut file = OpenOptions::new()
    .append(true)
    .create(true)
    .open(&name)?;
    println!("q - quit witing to file\n");
    cat(name);
    loop {
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input)?;
        if user_input.trim() == "q" {
            break;
        } else {
            file.write_all(user_input.as_bytes())?;
        }
    }
    Ok(())
}

pub fn cat(name: String) -> io::Result<()>{
    let content = fs::read_to_string(name)?;
    print!("{}", content);
    Ok(())
}

pub fn rm(name: String) -> io::Result<()>{
    remove_file(&name)?;
    Ok(())
}

pub fn rmdir(name: String) -> io::Result<()>{
    remove_dir(&name)?;
    Ok(())
}

pub fn rm_r(name: String) -> io::Result<()>{
    remove_dir_all(&name)?;
    Ok(())
}

pub fn mkdir(name: String) -> io::Result<()> {
    create_dir(name)?;
    Ok(())
}

pub fn mkdir_p(name: String) -> io::Result<()> {
    create_dir_all(name)?;
    Ok(())
}

pub fn help() {
    struct Command {
        command: String,
        description: String,
    }
    let mut commands: Vec<Command> = vec![
        Command {
            command: String::from("ls"),
            description:String::from("List files in current directory")
        },
        Command {
            command: String::from("ls -l"),
            description:String::from("List files in current directory with additional information")
        },
        Command {
            command: String::from("cd .."),
            description:String::from("Move one directory up")
        },
        Command {
            command: String::from("cd <folder_name>"),
            description:String::from("Move to a specific directory")
        },
        Command {
            command: String::from("pwd"),
            description:String::from("Display current folder")
        },
        Command {
            command: String::from("write <name>"),
            description:String::from("Append to an existing file or create and write to a new one")
        },
        Command {
            command: String::from("cat"),
            description:String::from("Display contents of a file")
        },
        Command {
            command: String::from("rm <file_name>"),
            description:String::from("Remove file")
        },
        Command {
            command: String::from("rmdir <folder_name>"),
            description:String::from("Remove empty folder")
        },
        Command {
            command: String::from("rm -r <folder_name>"),
            description:String::from("Remove any folder and everything inside it")
        },
        Command {
            command: String::from("mkdir <name>"),
            description:String::from("Create folder")
        },
        Command {
            command: String::from("mkdir -p <path>"),
            description:String::from("Create directory and missing parent directories if necessary")
        },
        Command {
            command: String::from("help"),
            description:String::from("Display available commands")
        },
    ];

    commands.sort_by(|a, b| a.command.cmp(&b.command));
    for command in commands {
        println!("{}: {}", command.command, command.description);
    }
}