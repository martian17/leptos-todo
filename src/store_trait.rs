use std::fs::File;
use std::fs::OpenOptions;
use serde::{Deserialize, Serialize};
use leptos::serde_json;

fn prompt_yes_no<T: std::fmt::Display>(prompt: T) -> bool {
    loop {
        print!("{} [y/n]: ", prompt);
        // Ensure the prompt is shown before reading input
        use std::io::{Write};
        std::io::stdout().flush().unwrap(); 

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();

        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please enter 'y' or 'n'."),
        }
    }
}

pub trait StoredState 
where Self: Sized + Serialize + for <'a> Deserialize<'a>{
    const FILE_PATH: &'static str;
    fn initial_value() -> Self;

    fn get () -> Self {
        let state_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(Self::FILE_PATH).unwrap_or_else(|_|panic!("Open {} failed", Self::FILE_PATH));
        return serde_json::from_reader(&state_file).unwrap_or_else(
            |err| {
                let metadata = std::fs::metadata(Self::FILE_PATH).unwrap();
                if metadata.len() == 0 {
                    let state = Self::initial_value();
                    serde_json::to_writer(&state_file, &state).unwrap_or_else(|e| {
                        panic!("Write to {} failed 1, {:?}", Self::FILE_PATH, e);
                    });
                    println!("Initialized {}", Self::FILE_PATH);
                    return state;
                }
                println!("len: {}", metadata.len());
                if prompt_yes_no(format!("deserialization failed with {:?}, edit {}?", err, Self::FILE_PATH)) {
                    loop {
                        if prompt_yes_no("Waiting for edit, try again now?") {
                            match serde_json::from_reader(OpenOptions::new()
                                .read(true).write(true).create(true)
                                .open(Self::FILE_PATH).unwrap()
                            ) {
                                Result::Ok(state) => {
                                    println!("Deserialization successful! Resuming program.");
                                    return state;
                                }
                                Result::Err(err) => {
                                    println!("Deserialization unsuccessful: {:?}. Please try again.", err);
                                }
                            }
                        } else {
                            println!("Terminating");
                            std::process::exit(0)
                        }
                    }
                } else if prompt_yes_no(format!("do you want to re-initialize {}? (Forced overwrite)", Self::FILE_PATH)) {
                    let state = Self::initial_value();
                    serde_json::to_writer(&state_file, &state).unwrap_or_else(|e| {
                        panic!("Write to {} failed 1, {:?}", Self::FILE_PATH, e);
                    });
                    println!("Re-initialized {}", Self::FILE_PATH);
                    return state;
                } else {
                    println!("Terminating");
                    std::process::exit(0)
                }
            }
        );
    }
    fn update (fun: impl FnOnce(&mut Self))
    where Self: Serialize{
        let mut state = Self::get();
        fun(&mut state);
        let state_file = File::create(Self::FILE_PATH).unwrap_or_else(|_| {
            unreachable!("Unable to open {}. It should have already been created by Self::get()", Self::FILE_PATH);
        });
        serde_json::to_writer(state_file, &state).unwrap_or_else(|e| {
            panic!("Write to {} failed, {:?}", Self::FILE_PATH, e);
        });
    }
}
