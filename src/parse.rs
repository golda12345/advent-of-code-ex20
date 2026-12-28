use crate::pulse_modules;
use scan_fmt::scan_fmt;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("parsed data is invalid")]
    InvalidData,
    #[error("cant read the file")]
    Io(#[from] std::io::Error),
    #[error("parse error")]
    ParseError(#[from] std::num::ParseIntError),
    #[error("scan error")]
    ScanError(#[from] scan_fmt::parse::ScanError),
}

pub fn parse_input_line(line: String) -> Result<(char, String, Vec<String>), DataError> {
    let (module_kind, module_name, dest_modules_str) =
        scan_fmt!(&line, "{/./}{} -> {/.*/}", char, String, String)?;

    let dest_modules = dest_modules_str.split(", ").map(String::from).collect();
    Ok((module_kind, module_name, dest_modules))
}

pub fn get_pulse_modules(
    file_path: &str,
) -> Result<HashMap<String, Box<dyn pulse_modules::PulseModule>>, DataError> {
    let reader = BufReader::new(File::open(file_path)?);

    let mut module_senders: HashMap<String, Vec<String>> = HashMap::new();
    for line in reader.lines() {
        let line = line?;

        let (module_kind, mut module_name, dest_modules) = parse_input_line(line)?;
        if module_kind == 'b' {
            module_name = "broadcaster".to_string();
        }

        for dest_module in dest_modules {
            module_senders
                .entry(dest_module)
                .or_default()
                .push(module_name.clone());
        }
    }

    let reader = BufReader::new(File::open(file_path)?);
    let mut all_modules = HashMap::new();
    for line in reader.lines() {
        let line = line?;

        let (module_kind, mut module_name, dest_modules) = parse_input_line(line)?;
        let new_module: Box<dyn pulse_modules::PulseModule> = match module_kind {
            '%' => Box::new(pulse_modules::FlipFlop::new(dest_modules)),
            'b' => {
                module_name = "broadcaster".to_string(); // b was taken for module_kind
                Box::new(pulse_modules::Broadcaster::new(dest_modules))
            }
            '&' => {
                let senders = module_senders
                    .remove(&module_name)
                    .ok_or(DataError::InvalidData)?;
                Box::new(pulse_modules::Conjunction::new(
                    dest_modules,
                    senders
                        .into_iter()
                        .map(|sender| (sender, pulse_modules::Pulse::Low))
                        .collect::<HashMap<String, pulse_modules::Pulse>>(),
                ))
            }
            _ => return Err(DataError::InvalidData),
        };
        all_modules.insert(module_name, new_module);
    }

    Ok(all_modules)
}
