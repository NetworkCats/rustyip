//! Data models for MMDB deserialization and JSON API serialization.

pub mod api;
pub mod mmdb;

use std::fmt::Write as _;
use std::io::Write as _;
use std::net::IpAddr;

pub use api::*;
// Mmdb types are re-exported as pub(crate) since they are internal deserialization details.
pub(crate) use mmdb::*;

// --- Conversion from MMDB record to API output ---

fn json_ip_string(ip: IpAddr) -> String {
    let mut ip_str = String::with_capacity(45);
    write!(ip_str, "{ip}").expect("IP address formatting cannot fail");
    ip_str
}

/// Serializes the IP-independent part of a `/json` response as a JSON object.
/// Combine it with an address via [`json_with_ip`].
pub fn serialize_mmdb_record_fields(record: &MmdbRecord<'_>) -> Vec<u8> {
    // Sized for a typical fully populated record to avoid regrowing the buffer.
    let mut buf = Vec::with_capacity(1536);
    serde_json::to_writer(&mut buf, record).expect("serializing MMDB lookup response cannot fail");
    buf
}

/// Builds the full `/json` body by prepending the `ip` field to the object
/// produced by [`serialize_mmdb_record_fields`].
pub fn json_with_ip(ip: IpAddr, fields: &[u8]) -> Vec<u8> {
    // `proxy` is always serialized, so the object is never empty and the
    // bytes after its opening brace start with the next field.
    debug_assert!(fields.starts_with(b"{\""));
    let mut buf = Vec::with_capacity(fields.len() + 48);
    // IP address text never contains characters that need JSON escaping.
    write!(buf, "{{\"ip\":\"{ip}\",").expect("writing to a Vec cannot fail");
    buf.extend_from_slice(&fields[1..]);
    buf
}

fn convert_names(names: &MmdbNames<'_>) -> Option<Names> {
    if names.is_empty() {
        return None;
    }
    Some(Names {
        german: names.german.map(str::to_owned),
        english: names.english.map(str::to_owned),
        spanish: names.spanish.map(str::to_owned),
        french: names.french.map(str::to_owned),
        japanese: names.japanese.map(str::to_owned),
        brazilian_portuguese: names.brazilian_portuguese.map(str::to_owned),
        russian: names.russian.map(str::to_owned),
        simplified_chinese: names.simplified_chinese.map(str::to_owned),
    })
}

pub fn from_mmdb_record(ip: IpAddr, record: &MmdbRecord<'_>) -> IpInfo {
    let city = if !record.city.is_empty() {
        Some(CityInfo {
            geoname_id: record.city.geoname_id,
            names: convert_names(&record.city.names),
        })
    } else {
        None
    };

    let continent = if !record.continent.is_empty() {
        Some(ContinentInfo {
            code: record.continent.code.map(|s| s.to_string()),
            geoname_id: record.continent.geoname_id,
            names: convert_names(&record.continent.names),
        })
    } else {
        None
    };

    let country = if !record.country.is_empty() {
        Some(CountryInfo {
            geoname_id: record.country.geoname_id,
            iso_code: record.country.iso_code.map(|s| s.to_string()),
            names: convert_names(&record.country.names),
        })
    } else {
        None
    };

    let location = if !record.location.is_empty() {
        Some(LocationInfo {
            accuracy_radius: record.location.accuracy_radius,
            latitude: record.location.latitude,
            longitude: record.location.longitude,
            metro_code: record.location.metro_code,
            time_zone: record.location.time_zone.map(|s| s.to_string()),
        })
    } else {
        None
    };

    let postal = if !record.postal.is_empty() {
        Some(PostalInfo {
            code: record.postal.code.map(|s| s.to_string()),
        })
    } else {
        None
    };

    let registered_country = if !record.registered_country.is_empty() {
        Some(CountryInfo {
            geoname_id: record.registered_country.geoname_id,
            iso_code: record.registered_country.iso_code.map(|s| s.to_string()),
            names: convert_names(&record.registered_country.names),
        })
    } else {
        None
    };

    let subdivisions = if record.subdivisions.is_empty() {
        None
    } else {
        Some(
            record
                .subdivisions
                .iter()
                .map(|s| SubdivisionInfo {
                    geoname_id: s.geoname_id,
                    iso_code: s.iso_code.map(|s| s.to_string()),
                    names: convert_names(&s.names),
                })
                .collect(),
        )
    };

    let asn = if !record.asn.is_empty() {
        Some(AsnInfo {
            autonomous_system_number: record.asn.autonomous_system_number,
            autonomous_system_organization: record
                .asn
                .autonomous_system_organization
                .map(|s| s.to_string()),
            as_domain: record.asn.as_domain.map(|s| s.to_string()),
        })
    } else {
        None
    };

    let proxy = ProxyInfo::from(record.proxy);

    IpInfo {
        ip: json_ip_string(ip),
        city,
        continent,
        country,
        location,
        postal,
        registered_country,
        subdivisions,
        asn,
        proxy,
    }
}

pub fn get_en_name(names: &Option<Names>) -> &str {
    names
        .as_ref()
        .and_then(|n| n.english.as_deref())
        .unwrap_or_default()
}

pub fn get_localized_name<'a>(names: &'a Option<Names>, mmdb_key: &str) -> &'a str {
    names
        .as_ref()
        .and_then(|n| match mmdb_key {
            "de" => n.german.as_deref().or(n.english.as_deref()),
            "es" => n.spanish.as_deref().or(n.english.as_deref()),
            "fr" => n.french.as_deref().or(n.english.as_deref()),
            "ja" => n.japanese.as_deref().or(n.english.as_deref()),
            "pt-BR" => n.brazilian_portuguese.as_deref().or(n.english.as_deref()),
            "ru" => n.russian.as_deref().or(n.english.as_deref()),
            "zh-CN" => n.simplified_chinese.as_deref().or(n.english.as_deref()),
            _ => n.english.as_deref(),
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
