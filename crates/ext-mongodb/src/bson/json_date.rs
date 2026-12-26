//! The dates of extended JSON (`{"$date": "2020-01-02T03:04:05.678Z"}`),
//! read as libbson reads them.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

use crate::exception;

const FORMAT: &str = "use ISO8601 format yyyy-mm-ddThh:mm plus timezone, either \"Z\" or like \"+0500\" or like \"+05:00\"";

/// The milliseconds since 1970 of an ISO 8601 date with a time zone.
pub fn parse_iso8601(text: &str) -> Result<i64, Thrown> {
    parse(text).map_err(|reason| {
        exception::unexpected_value(format!("Could not parse \"{text}\" as date: {reason}"))
    })
}

/// A field of `text` up to one of `ends`, with that character; `None` when
/// none of them comes.
fn field<'a>(text: &mut &'a str, ends: &[char]) -> Option<(&'a str, char)> {
    let (index, end) = text.char_indices().find(|(_, c)| ends.contains(c))?;
    let found = text.get(..index)?;
    *text = text.get(index + end.len_utf8()..)?;
    Some((found, end))
}

/// A number of exactly `digits` digits between `min` and `max`.
fn number(text: &str, digits: usize, min: i64, max: i64) -> Option<i64> {
    if text.len() != digits || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse()
        .ok()
        .filter(|number| (min..=max).contains(number))
}

fn parse(text: &str) -> Result<i64, String> {
    let mut rest = text;
    let mut required = |ends: &[char]| field(&mut rest, ends).ok_or_else(|| FORMAT.to_owned());
    let (year, _) = required(&['-'])?;
    let (month, _) = required(&['-'])?;
    let (day, _) = required(&['T'])?;
    let (hour, _) = required(&[':'])?;
    let (minute, after_minute) = required(&[':', '+', '-', 'Z'])?;

    let integer = |name: &str| format!("{name} must be an integer");
    let year = number(year, 4, 0, 9999).ok_or_else(|| integer("year"))?;
    let month = number(month, 2, 1, 12).ok_or_else(|| integer("month"))?;
    let day = number(day, 2, 1, 31).ok_or_else(|| integer("day"))?;
    let hour = number(hour, 2, 0, 23).ok_or_else(|| integer("hour"))?;
    let minute = number(minute, 2, 0, 59).ok_or_else(|| integer("minute"))?;

    let mut zone = Some(after_minute).filter(|c| *c != ':');
    let (mut second, mut millisecond) = (0, 0);
    if zone.is_none() {
        let mut after = None;
        let mut second_text = rest;
        if let Some((found, end)) = field(&mut rest, &['.', '+', '-', 'Z']) {
            second_text = found;
            after = Some(end);
        }
        second = number(second_text, 2, 0, 60).ok_or_else(|| integer("seconds"))?;
        if after == Some('.') {
            let mut text = rest
                .split_once(|c: char| !c.is_ascii_digit())
                .map_or(rest, |(digits, _)| digits);
            after = None;
            if let Some((found, end)) = field(&mut rest, &['+', '-', 'Z']) {
                text = found;
                after = Some(end);
            }
            if text.is_empty() {
                return Err("reached end of date while looking for milliseconds".to_owned());
            }
            millisecond = (1..=3)
                .contains(&text.len())
                .then(|| number(text, text.len(), 0, 999))
                .flatten()
                .ok_or_else(|| integer("milliseconds"))?;
            millisecond *= [1, 100, 10, 1].get(text.len()).copied().unwrap_or(1);
        }
        zone = after;
    }
    let offset = match zone {
        Some('Z') if rest.is_empty() => 0,
        Some(sign @ ('+' | '-')) => {
            let minutes = offset(rest)?;
            if sign == '+' { minutes } else { -minutes }
        }
        _ => return Err("timezone is required".to_owned()),
    };
    let minutes = (days(year, month, day) * 24 + hour) * 60 + minute - offset;
    Ok((minutes * 60 + second) * 1000 + millisecond)
}

/// The minutes of `0530` or `05:30`.
fn offset(text: &str) -> Result<i64, String> {
    let digits = match text.split_once(':') {
        Some((hours, minutes)) if hours.len() == 2 => format!("{hours}{minutes}"),
        _ => text.to_owned(),
    };
    let unreadable = || "could not parse timezone".to_owned();
    let value = number(&digits, 4, 0, 9999).ok_or_else(unreadable)?;
    let (hours, minutes) = (value / 100, value % 100);
    if hours > 23 {
        return Err("timezone hour must be at most 23".to_owned());
    }
    if minutes > 59 {
        return Err("timezone minute must be at most 59".to_owned());
    }
    Ok(hours * 60 + minutes)
}

/// The days from 1970-01-01 to a date of the Gregorian calendar. A day
/// after the end of its month is in the next month.
const fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}
