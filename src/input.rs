use std::io::{self, BufRead};

use memchr::memchr;

use crate::{Solver, Temp};

pub fn process_measurements<R, S>(reader: R, solver: &mut S) -> io::Result<()>
where
    R: BufRead,
    S: Solver,
{
    for line in reader.lines() {
        let line = line?;
        let Some((station, temp)) = line.split_once(';') else {
            continue;
        };

        solver.process(station, parse_temperature_tenths(temp)?);
    }

    Ok(())
}

pub fn process_measurements_bytes<S>(bytes: &[u8], solver: &mut S) -> io::Result<()>
where
    S: Solver,
{
    let mut line_start = 0;

    while line_start < bytes.len() {
        let line_end =
            memchr(b'\n', &bytes[line_start..]).map_or(bytes.len(), |offset| line_start + offset);
        let line = trim_trailing_carriage_return(&bytes[line_start..line_end]);

        if !line.is_empty() {
            let Some(separator) = memchr(b';', line) else {
                line_start = line_end + 1;
                continue;
            };
            let temp = parse_temperature_tenths_bytes(&line[separator + 1..])?;

            solver.process_bytes(&line[..separator], temp)?;
        }

        line_start = line_end + 1;
    }

    Ok(())
}

pub fn parse_temperature_tenths(value: &str) -> io::Result<Temp> {
    let (negative, value) = value
        .strip_prefix('-')
        .map_or((false, value), |value| (true, value));
    if value.starts_with('+') {
        return Err(invalid_temperature(value));
    }

    let Some((whole, fraction)) = value.split_once('.') else {
        return Err(invalid_temperature(value));
    };

    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid_temperature(value));
    }
    let whole: Temp = whole.parse().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid temperature {value:?}: {error}"),
        )
    })?;
    let fraction = fraction.as_bytes();
    if fraction.len() != 1 || !fraction[0].is_ascii_digit() {
        return Err(invalid_temperature(value));
    }

    let temp = whole * 10 + Temp::from(fraction[0] - b'0');
    Ok(if negative { -temp } else { temp })
}

fn invalid_temperature(value: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid temperature {value:?}"),
    )
}

fn parse_temperature_tenths_bytes(value: &[u8]) -> io::Result<Temp> {
    let neg = (value[0] == b'-') as usize;
    let frac = (value[value.len() - 1] - b'0') as Temp;
    let ones = (value[value.len() - 3] - b'0') as Temp;
    let has_tens = (value.len() - neg > 3) as Temp;
    let tens = has_tens * (value[neg] - b'0') as Temp;
    let sign = 1 - 2 * neg as Temp;
    Ok(sign * (tens * 100 + ones * 10 + frac))
}

fn trim_trailing_carriage_return(value: &[u8]) -> &[u8] {
    value.strip_suffix(b"\r").unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use crate::{Solver, StationResult, Temp};

    use super::{parse_temperature_tenths, process_measurements_bytes};

    #[test]
    fn parses_temperature_as_tenths() {
        assert_eq!(parse_temperature_tenths("12.0").unwrap(), 120);
        assert_eq!(parse_temperature_tenths("12.3").unwrap(), 123);
        assert_eq!(parse_temperature_tenths("-4.5").unwrap(), -45);
    }

    #[test]
    fn rejects_temperatures_outside_challenge_format() {
        for value in ["+12.3", "12", "12.", ".3", "12.34", "12.3.4", "a.1"] {
            assert!(
                parse_temperature_tenths(value).is_err(),
                "{value:?} should be rejected"
            );
        }
    }

    #[test]
    fn processes_measurements_from_bytes() {
        #[derive(Default)]
        struct RecordingSolver(Vec<(String, Temp)>);

        impl Solver for RecordingSolver {
            fn process(&mut self, station: &str, temp: Temp) {
                self.0.push((station.to_string(), temp));
            }

            fn finish(self) -> Vec<StationResult> {
                Vec::new()
            }
        }

        let mut solver = RecordingSolver::default();
        process_measurements_bytes(b"Hamburg;12.0\nIstanbul;-4.5\n", &mut solver).unwrap();

        assert_eq!(
            solver.0,
            vec![("Hamburg".to_string(), 120), ("Istanbul".to_string(), -45)]
        );
    }
}
