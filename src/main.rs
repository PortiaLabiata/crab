use std::env;
use std::io;
use std::fs;
use std::io::{Read, Error, BufReader, BufRead};
use std::process::exit;

struct Arguments {
    names: Vec<String>,
    number: bool,
    show_ends: bool,
    number_nonblank: bool,
}

impl Default for Arguments {
    fn default() -> Self {
        Arguments {
            names: vec![],
            number: false,
            show_ends: false,
            number_nonblank: false,
        }
    }
}

impl TryFrom<env::Args> for Arguments {
    type Error = String;

    fn try_from(value: env::Args) -> Result<Self, Self::Error> {
        let mut result = Arguments::default();
        let names = &mut result.names;
        let mut in_positional = false;

        for arg in value.skip(1) {
            if in_positional {
                names.push(arg);
                continue;
            }

            if arg.starts_with("-") {
                match &arg[..] {
                    "-n" | "--number" => result.number = true,
                    "-E" | "--show-ends" => result.show_ends = true,
                    "-b" | "--number-nonblank" => {
                        result.number_nonblank = true;
                        result.number = false;
                    }
                    "--" => in_positional = true,
                    _ => return Err(arg.to_string()),
                }
            } else {
                in_positional = true;
            }
        }

        if names.is_empty() {
            names.push("-".to_string());
        }
        Ok(result)
    }
}

fn make_reader(name: &str) -> Result<Box<dyn Read>, Error> {
    if name == "-" {
        Ok(Box::new(io::stdin()))
    } else {
        fs::File::open(name)
            .map(|v| Box::new(v) as Box<dyn Read>)
    }
}

fn main() {
    let args = match Arguments::try_from(env::args()) {
        Ok(v) => v,
        Err(s) => {
            eprintln!("Invalid argument: {}", s);
            exit(1);
        }
    };

    let readers = args.names
        .iter()
        .map(|n| make_reader(n));
    let names = args.names.iter();
    let pairs = names.zip(readers);

    let mut counter = 0;
    for (name, reader) in pairs {
        let reader = match reader {
            Ok(v) => BufReader::new(v),
            Err(e) => {
                eprintln!("Couldn't read file {}: {}", name, e);
                exit(1);
            }
        };

        for line in  reader.lines() {
            let line = match line {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Couldn't read line: {}", e);
                    exit(1);
                }
            };

            if (args.number_nonblank && !line.is_empty()) ||
                args.number
            {
                print!("{} ", counter);
                counter += 1;
            }

            print!("{}", line.trim());

            if args.show_ends {
                print!("$");
            }
            println!("");
        }
    }
}
