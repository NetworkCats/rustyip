//! Application configuration loaded from environment variables.

use std::env;
use std::net::SocketAddr;

#[derive(Debug)]
pub struct Config {
    pub listen_addr: SocketAddr,
    pub db_path: String,
    pub db_update_url: String,
    /// Anchor UTC time for the update schedule, as (hour, minute).
    /// Updates run at this time and every `db_update_interval_hours` thereafter.
    pub db_update_time_utc: (u8, u8),
    /// Hours between update ticks. Must divide 24 evenly (1, 2, 3, 4, 6, 8, 12, 24).
    pub db_update_interval_hours: u8,
    pub site_domain: String,
    pub ipv4_domain: String,
    pub dev_mode: bool,
}

fn parse_time_utc(s: &str) -> Result<(u8, u8), &'static str> {
    let (hour, minute) = s
        .split_once(':')
        .ok_or("DB_UPDATE_TIME_UTC must be in HH:MM format")?;
    let hour: u8 = hour
        .parse()
        .map_err(|_| "DB_UPDATE_TIME_UTC hour must be a valid integer")?;
    let minute: u8 = minute
        .parse()
        .map_err(|_| "DB_UPDATE_TIME_UTC minute must be a valid integer")?;
    if hour >= 24 {
        return Err("DB_UPDATE_TIME_UTC hour must be 0-23");
    }
    if minute >= 60 {
        return Err("DB_UPDATE_TIME_UTC minute must be 0-59");
    }
    Ok((hour, minute))
}

fn parse_interval_hours(s: &str) -> Result<u8, &'static str> {
    let hours: u8 = s
        .parse()
        .map_err(|_| "DB_UPDATE_INTERVAL_HOURS must be a valid integer 1-24")?;
    if !(1..=24).contains(&hours) {
        return Err("DB_UPDATE_INTERVAL_HOURS must be 1-24");
    }
    if !24_u8.is_multiple_of(hours) {
        return Err("DB_UPDATE_INTERVAL_HOURS must divide 24 evenly (1, 2, 3, 4, 6, 8, 12, 24)");
    }
    Ok(hours)
}

impl Config {
    pub fn from_env() -> Result<Self, &'static str> {
        Self::from_lookup(|key| env::var(key).ok())
    }

    fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, &'static str> {
        let listen_addr = get("LISTEN_ADDR")
            .unwrap_or_else(|| "0.0.0.0:3000".to_string())
            .parse()
            .map_err(|_| "LISTEN_ADDR must be a valid socket address")?;

        let db_path = get("DB_PATH").unwrap_or_else(|| "data/Merged-IP.mmdb".to_string());

        let db_update_url = get("DB_UPDATE_URL").unwrap_or_else(|| {
            "https://github.com/NetworkCats/Merged-IP-Data/releases/latest/download/Merged-IP.mmdb"
                .to_string()
        });

        let db_update_time_utc =
            parse_time_utc(&get("DB_UPDATE_TIME_UTC").unwrap_or_else(|| "00:20".to_string()))?;

        let db_update_interval_hours = parse_interval_hours(
            &get("DB_UPDATE_INTERVAL_HOURS").unwrap_or_else(|| "6".to_string()),
        )?;

        let site_domain = get("SITE_DOMAIN").unwrap_or_else(|| "localhost".to_string());

        let ipv4_domain = get("IPV4_DOMAIN").unwrap_or_default();

        let dev_mode = get("DEV_MODE")
            .unwrap_or_default()
            .eq_ignore_ascii_case("true");

        Ok(Self {
            listen_addr,
            db_path,
            db_update_url,
            db_update_time_utc,
            db_update_interval_hours,
            site_domain,
            ipv4_domain,
            dev_mode,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn with_setting(key: &str, value: &str) -> Result<Config, &'static str> {
        Config::from_lookup(|name| (name == key).then(|| value.to_owned()))
    }

    #[test]
    fn defaults_when_no_env_vars() {
        let config = Config::from_lookup(|_| None).unwrap();
        assert_eq!(config.listen_addr.to_string(), "0.0.0.0:3000");
        assert_eq!(config.db_path, "data/Merged-IP.mmdb");
        assert!(config.db_update_url.contains("Merged-IP.mmdb"));
        assert_eq!(config.db_update_time_utc, (0, 20));
        assert_eq!(config.db_update_interval_hours, 6);
        assert_eq!(config.site_domain, "localhost");
        assert!(config.ipv4_domain.is_empty());
        assert!(!config.dev_mode);
    }

    #[test]
    fn custom_listen_addr() {
        let config = with_setting("LISTEN_ADDR", "127.0.0.1:8080").unwrap();
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:8080");
    }

    #[test]
    fn custom_db_path() {
        let config = with_setting("DB_PATH", "/tmp/test.mmdb").unwrap();
        assert_eq!(config.db_path, "/tmp/test.mmdb");
    }

    #[test]
    fn custom_update_url() {
        let config = with_setting("DB_UPDATE_URL", "https://example.com/db.mmdb").unwrap();
        assert_eq!(config.db_update_url, "https://example.com/db.mmdb");
    }

    #[test]
    fn custom_update_time() {
        let config = with_setting("DB_UPDATE_TIME_UTC", "03:45").unwrap();
        assert_eq!(config.db_update_time_utc, (3, 45));
    }

    #[test]
    fn custom_update_interval() {
        let config = with_setting("DB_UPDATE_INTERVAL_HOURS", "12").unwrap();
        assert_eq!(config.db_update_interval_hours, 12);
    }

    #[test]
    fn custom_site_domain() {
        let config = with_setting("SITE_DOMAIN", "ip.example.com").unwrap();
        assert_eq!(config.site_domain, "ip.example.com");
    }

    #[test]
    fn custom_ipv4_domain() {
        let config = with_setting("IPV4_DOMAIN", "noipv6.org").unwrap();
        assert_eq!(config.ipv4_domain, "noipv6.org");
    }

    #[test]
    fn dev_mode_enabled() {
        let config = with_setting("DEV_MODE", "true").unwrap();
        assert!(config.dev_mode);
    }

    #[test]
    fn dev_mode_case_insensitive() {
        let config = with_setting("DEV_MODE", "True").unwrap();
        assert!(config.dev_mode);
    }

    #[test]
    fn dev_mode_explicitly_disabled() {
        let config = with_setting("DEV_MODE", "false").unwrap();
        assert!(!config.dev_mode);
    }

    #[test]
    fn invalid_listen_addr_returns_error() {
        let error = with_setting("LISTEN_ADDR", "not-a-socket-addr").unwrap_err();
        assert!(error.contains("LISTEN_ADDR must be a valid socket address"));
    }

    #[test]
    fn invalid_update_time_returns_error() {
        let error = with_setting("DB_UPDATE_TIME_UTC", "not-a-time").unwrap_err();
        assert!(error.contains("DB_UPDATE_TIME_UTC must be in HH:MM format"));
    }

    #[test]
    fn update_time_invalid_hour_returns_error() {
        let error = with_setting("DB_UPDATE_TIME_UTC", "25:00").unwrap_err();
        assert!(error.contains("DB_UPDATE_TIME_UTC hour must be 0-23"));
    }

    #[test]
    fn update_time_invalid_minute_returns_error() {
        let error = with_setting("DB_UPDATE_TIME_UTC", "01:60").unwrap_err();
        assert!(error.contains("DB_UPDATE_TIME_UTC minute must be 0-59"));
    }

    #[test]
    fn update_interval_non_divisor_returns_error() {
        let error = with_setting("DB_UPDATE_INTERVAL_HOURS", "5").unwrap_err();
        assert!(error.contains("DB_UPDATE_INTERVAL_HOURS must divide 24 evenly"));
    }

    #[test]
    fn update_interval_zero_returns_error() {
        let error = with_setting("DB_UPDATE_INTERVAL_HOURS", "0").unwrap_err();
        assert!(error.contains("DB_UPDATE_INTERVAL_HOURS must be 1-24"));
    }

    #[test]
    fn update_interval_invalid_returns_error() {
        let error = with_setting("DB_UPDATE_INTERVAL_HOURS", "not-a-number").unwrap_err();
        assert!(error.contains("DB_UPDATE_INTERVAL_HOURS must be a valid integer 1-24"));
    }
}
