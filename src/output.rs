use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

use crate::{StationResult, format_temperature_tenths};

pub fn write_results_to_path(path: Option<&str>, results: &[StationResult]) -> io::Result<()> {
    match path {
        Some(path) => {
            let file = File::create(path)?;
            let writer = BufWriter::new(file);
            write_results(writer, results)
        }
        None => {
            let stdout = io::stdout();
            let writer = stdout.lock();
            write_results(writer, results)
        }
    }
}

pub fn write_results<W>(mut writer: W, results: &[StationResult]) -> io::Result<()>
where
    W: Write,
{
    write!(writer, "{{")?;
    for (index, result) in results.iter().enumerate() {
        if index > 0 {
            write!(writer, ", ")?;
        }

        write!(
            writer,
            "{}={}/{}/{}",
            result.station,
            format_temperature_tenths(result.min),
            format_temperature_tenths(result.mean),
            format_temperature_tenths(result.max)
        )?;
    }
    writeln!(writer, "}}")
}

#[cfg(test)]
mod tests {
    use crate::StationResult;

    use super::write_results;

    #[test]
    fn writes_challenge_output_format() {
        let mut output = Vec::new();
        let results = [StationResult {
            station: "Tokyo".to_string(),
            min: 12,
            mean: 34,
            max: 56,
        }];

        write_results(&mut output, &results).unwrap();

        assert_eq!(String::from_utf8(output).unwrap(), "{Tokyo=1.2/3.4/5.6}\n");
    }
}
