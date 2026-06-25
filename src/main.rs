use std::env;
use std::io;
use std::fs;
use std::io::{Read, Error};
use std::process::exit;

struct Arguments {
    names: Vec<String>,
}

impl From<env::Args> for Arguments {
    fn from(value: env::Args) -> Self {
        let mut names: Vec<_> = value
            .skip(1)
            .collect();

        if names.is_empty() {
            names.push("-".to_string());
        }
        Arguments { names }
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

fn exit_on_error<T>(name: &str, v: Result<T, Error>) -> T {
    match v {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Couldn't operate file {}: {}", name, e);
            exit(1);
        }
    }
}

fn main() {
    let args = Arguments::from(env::args());

    let readers = args.names
        .iter()
        .map(|n| make_reader(n));

    let names = args.names.iter();

    let pairs = names.zip(readers);

    for (name, reader) in pairs {
        let mut s = String::new();
        let mut reader = exit_on_error(name, reader);
        let _ = exit_on_error(name, reader.read_to_string(&mut s));
        print!("{}", s);
    }
}
