use std::{fs};
use reqwest::header::COOKIE;
use std::io::Error;
use std::path::Path;
use std::env;



fn get_cookie_from_file() -> Result<String, Box<dyn std::error::Error>> {
    const COOKIE_PATH: &str = "/home/smiil/.adventofcode_cookie.txt";

    let filepath = Path::new(COOKIE_PATH);
    if !filepath.exists() {
        let result = fs::write(filepath, "Replace this with cookie value.");
        match result {
            Ok(()) => println!("Cookie file not found. Dummy file created, please paste cookie. Chromium inspect -> Application -> Cookies"),
            Err(e) => println!("Error creating file: {} - {}", COOKIE_PATH,e)
        }
    } else {
        println!("Cookie file found. Reading..");
    }

    let cookie= fs::read_to_string(filepath)?.trim().to_string();
    return Ok(cookie);
}

fn get_data(auth: String, url: String) -> Result<String, reqwest::Error> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("AoCInputYoinker/1.0")
        .cookie_store(true)
        .build()?;

    let res = client
        .get(url)
        .header(COOKIE, format!("session={}",auth))
        .send()?
        .text()?;

    Ok(res)
}

fn save_data(file_path: String, data: &String ) -> Result<(), Error> {
  
    let path = Path::new(&file_path);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let result = fs::write(file_path, data);
    result
}

fn parse_args() -> (String, String){
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        println!("Usage: aocinput <4-digit year> <1–2 digit date>");
        std::process::exit(1);
    }

    println!("Getting input for Year: {}, Day: {}", args[1], args[2]);
    (args[1].clone(), args[2].clone())
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    
    let (year, day) = parse_args();
    let api_url = format!( "https://adventofcode.com/{}/day/{}/input",year,day);
    let output_file_path = format!("/home/smiil/aoc/{}/input.txt",year);

    let cookie = get_cookie_from_file()?; 
    let data = get_data(cookie, api_url)?;
    save_data(output_file_path, &data)?;

   Ok(()) 
    
}

