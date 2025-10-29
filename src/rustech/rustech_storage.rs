use tinyfiledialogs::{YesNo, MessageBoxIcon};
use std::fs::File;
use std::io::BufReader;
use std::io::Write;
use std::io::Read;
use std::collections::HashMap;

use super::rustech_web;

pub fn confirm(message: &str) -> YesNo {
    let choice = tinyfiledialogs::message_box_yes_no("Confirm?", message,
                                                     MessageBoxIcon::Question, YesNo::No);
    return choice;
}

pub fn save_file() -> String {
    let save_file: String;

    match tinyfiledialogs::save_file_dialog("Save", ".") {
        Some(file) => save_file = file,
        None => save_file = "null".to_string(),
    }

    return format!("{save_file}.json");
}

pub fn open_file() -> String{
    let open_file: String;
    match tinyfiledialogs::open_file_dialog("Open", ".", None) {
        Some(file) => open_file = file,
        None => open_file = "null".to_string(),
    }

    return open_file;
}

pub fn data_to_file(full_path: &str, units: &HashMap<usize, rustech_web::Unit>) -> std::io::Result<()> {
    let data_string: String = serde_json::to_string(&units).unwrap();
    let mut file = File::create(full_path)?;
    file.write_all(data_string.as_bytes())?;
    Ok(())
}

pub fn file_to_data(full_path: &str) -> std::io::Result<HashMap<usize, rustech_web::Unit>>{
    let file = File::open(full_path)?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;

    let data_string: HashMap<usize, rustech_web::Unit> = serde_json::from_str(&contents)?;
    Ok(data_string)
}