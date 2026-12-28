use crate::errors::*;
use chrono::NaiveDate;
use serde_json::Value;
use uuid::Uuid;
use validator::ValidateEmail;
pub fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 254 && !s.chars().any(char::is_control))
        .ok_or(INVALID)
}
pub fn id(v: &Value, key: &str) -> Result<Uuid> {
    text(v, key)?.parse().map_err(|_| INVALID)
}
pub fn date(v: &Value, key: &str) -> Result<NaiveDate> {
    text(v, key)?.parse().map_err(|_| INVALID)
}
pub fn email(v: &Value) -> Result<String> {
    let s = text(v, "email")?.to_lowercase();
    if !s.validate_email() {
        return Err(INVALID);
    }
    Ok(s)
}
pub fn number(v: &Value) -> Result<String> {
    Ok(format!("{:02}", region_number(v, "number")?))
}
pub fn region_number(v: &Value, key: &str) -> Result<i32> {
    let s = text(v, key)?;
    if s.len() > 3 || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(INVALID);
    }
    let n = s.parse::<i32>().map_err(|_| INVALID)?;
    if n == 0 {
        return Err(INVALID);
    }
    Ok(n)
}
pub fn today() -> NaiveDate {
    (chrono::Utc::now() + chrono::Duration::hours(7)).date_naive()
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn nomor_kanonis() {
        for s in ["1", "01", "001"] {
            assert_eq!(number(&json!({"number":s})).unwrap(), "01");
        }
        for s in ["0", "-1", "3.0", "1000"] {
            assert!(number(&json!({"number":s})).is_err());
        }
    }
    #[test]
    fn email_pengurus() {
        assert_eq!(
            email(&json!({"email":"  Ketua@EXAMPLE.TEST "})).unwrap(),
            "ketua@example.test"
        );
        assert!(email(&json!({"email":"tanpa-domain"})).is_err());
    }
}
