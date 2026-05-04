use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::env;
use std::path::Path;

fn main() {
    // Collect the command-line arguments into a vector of strings.
    let args: Vec<String> = env::args().collect();
    let mut filename = String::new();
    // The first argument is the path that was used to call the program.
    println!("My path is {}.", args[0]);

    if args.len() > 1 {
        // If there are more than one arguments, print the second one.
        filename = args[1].clone();
        println!("The second argument is {}.", filename);
    } else {
        println!("No second argument provided.");
    }

    if Path::new(&filename).exists() {
        println!("Bestand bestaat");
    } else {
        println!("Bestand bestaat niet, ik zal het aanmaken");
        File::create(&filename).expect("Kon bestand niet aanmaken");
        println!("Bestand aangemaakt");
        fs::write(&filename, "Hallo wereld!").expect("Kon niet schrijven naar bestand");
    }

    let file = File::open(&filename);
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            match error.kind() {
                std::io::ErrorKind::NotFound => {
                    panic!("File not found: {}", error)
                }
                _ => {
                    panic!("Error opening file: {}", error)
                }
            }
        }
    };
    
    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => {
                panic!("Error reading line: {}", error)
            }
        }
    }
}
