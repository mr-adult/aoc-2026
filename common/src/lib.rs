use std::fs::{File, OpenOptions};
use std::io::BufReader;
use std::process::ExitCode;

pub fn open_data(day: u8) -> Result<BufReader<File>, ExitCode> {
    let input = OpenOptions::new()
        .read(true)
        .write(false)
        .open(format!("./days/day{day}/data.txt"))
        .map_err(|err| {
            eprintln!("Failed to read data. Message: `{err}`");
            ExitCode::from(1)
        })?;

    Ok(BufReader::new(input))
}
