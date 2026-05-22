use std::{
    env,
    fs::{self, File},
    io::{self, Read},
};

fn main() {
    
    // for io
    let args: Vec<String> = env::args().collect();
    let in_file_path = if args.len() >= 2 {
        args[1].clone()
    } else {
        String::from("source.txt")
    };
    let out_file_path = if args.len() >= 3 {
        args[2].clone()
    } else {
        String::from("bf.txt")
    };

    // for input files
    let mut bf_code = match fs::read_to_string(in_file_path.clone()) {
        Err(why) => panic!("could not read file {}: {}", in_file_path, why),
        Ok(code) => code,
    };

    // for output file
    let mut c_code = String::new();
    let mut out_file = match File::create(&out_file_path) {
        Err(why) => panic!("could not create {}: {}", &out_file_path, why),
        Ok(file) => file,
    };

    // for transpile
   
    
    
    for taken in bf_code.chars() {
        
    }


}
