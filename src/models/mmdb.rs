//! Borrowed database records. Serde also writes these directly to the JSON
//! cache, omitting missing fields with the same rules as the owned API model.

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbRecord<'a> {
    #[serde(borrow, default, skip_serializing_if = "MmdbCity::is_empty")]
    pub city: MmdbCity<'a>,
    #[serde(default, skip_serializing_if = "MmdbContinent::is_empty")]
    pub continent: MmdbContinent<'a>,
    #[serde(default, skip_serializing_if = "MmdbCountry::is_empty")]
    pub country: MmdbCountry<'a>,
    #[serde(default, skip_serializing_if = "MmdbLocation::is_empty")]
    pub location: MmdbLocation<'a>,
    #[serde(default, skip_serializing_if = "MmdbPostal::is_empty")]
    pub postal: MmdbPostal<'a>,
    #[serde(default, skip_serializing_if = "MmdbCountry::is_empty")]
    pub registered_country: MmdbCountry<'a>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subdivisions: Vec<MmdbSubdivision<'a>>,
    #[serde(default, skip_serializing_if = "MmdbAsn::is_empty")]
    pub asn: MmdbAsn<'a>,
    #[serde(default)]
    pub proxy: MmdbProxy,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbCity<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geoname_id: Option<u32>,
    #[serde(borrow, default, skip_serializing_if = "MmdbNames::is_empty")]
    pub names: MmdbNames<'a>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbContinent<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geoname_id: Option<u32>,
    #[serde(borrow, default, skip_serializing_if = "MmdbNames::is_empty")]
    pub names: MmdbNames<'a>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbCountry<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geoname_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_code: Option<&'a str>,
    #[serde(borrow, default, skip_serializing_if = "MmdbNames::is_empty")]
    pub names: MmdbNames<'a>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbLocation<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accuracy_radius: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metro_code: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<&'a str>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbPostal<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<&'a str>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbSubdivision<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geoname_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_code: Option<&'a str>,
    #[serde(borrow, default, skip_serializing_if = "MmdbNames::is_empty")]
    pub names: MmdbNames<'a>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbAsn<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autonomous_system_number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autonomous_system_organization: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_domain: Option<&'a str>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone, Copy)]
pub struct MmdbProxy {
    #[serde(default)]
    pub is_proxy: bool,
    #[serde(default)]
    pub is_vpn: bool,
    #[serde(default)]
    pub is_tor: bool,
    #[serde(default)]
    pub is_hosting: bool,
    #[serde(default)]
    pub is_cdn: bool,
    #[serde(default)]
    pub is_school: bool,
    #[serde(default)]
    pub is_anonymous: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct MmdbNames<'a> {
    #[serde(rename = "de", default, skip_serializing_if = "Option::is_none")]
    pub german: Option<&'a str>,
    #[serde(rename = "en", default, skip_serializing_if = "Option::is_none")]
    pub english: Option<&'a str>,
    #[serde(rename = "es", default, skip_serializing_if = "Option::is_none")]
    pub spanish: Option<&'a str>,
    #[serde(rename = "fr", default, skip_serializing_if = "Option::is_none")]
    pub french: Option<&'a str>,
    #[serde(rename = "ja", default, skip_serializing_if = "Option::is_none")]
    pub japanese: Option<&'a str>,
    #[serde(rename = "pt-BR", default, skip_serializing_if = "Option::is_none")]
    pub brazilian_portuguese: Option<&'a str>,
    #[serde(rename = "ru", default, skip_serializing_if = "Option::is_none")]
    pub russian: Option<&'a str>,
    #[serde(rename = "zh-CN", default, skip_serializing_if = "Option::is_none")]
    pub simplified_chinese: Option<&'a str>,
}

impl MmdbNames<'_> {
    pub fn is_empty(&self) -> bool {
        self.english.is_none()
            && self.german.is_none()
            && self.spanish.is_none()
            && self.french.is_none()
            && self.japanese.is_none()
            && self.brazilian_portuguese.is_none()
            && self.russian.is_none()
            && self.simplified_chinese.is_none()
    }
}

impl MmdbCity<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.geoname_id.is_none() && self.names.is_empty()
    }
}

impl MmdbContinent<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.code.is_none() && self.geoname_id.is_none() && self.names.is_empty()
    }
}

impl MmdbCountry<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.geoname_id.is_none() && self.iso_code.is_none() && self.names.is_empty()
    }
}

impl MmdbLocation<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.accuracy_radius.is_none()
            && self.latitude.is_none()
            && self.longitude.is_none()
            && self.metro_code.is_none()
            && self.time_zone.is_none()
    }
}

impl MmdbPostal<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.code.is_none()
    }
}

impl MmdbAsn<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.autonomous_system_number.is_none()
            && self.autonomous_system_organization.is_none()
            && self.as_domain.is_none()
    }
}
