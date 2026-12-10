//! Local city, administrative area and country lookup. Input stays in the viewer.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct City {
    pub label: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    pub zone: String,
}
pub fn search(input: &str) -> Vec<City> {
    static ROWS: OnceLock<Vec<&'static str>> = OnceLock::new();
    let query=input.trim().to_lowercase();
    if query.chars().count()<2 {return Vec::new()}
    let rows=ROWS.get_or_init(||include_str!("cities.tsv").lines().collect());
    let mut results=Vec::new();
    let (city,area)=query.split_once(',').unwrap_or((&query,""));
    let mut try_query=|city:&str,area:&str| {
        let city=city.trim();let area=area.trim_matches(|c:char|c==',' || c.is_whitespace());
        if city.len()<2 {return}
        let start=rows.partition_point(|line| *line<city);
        for line in rows[start..].iter().take_while(|line|line.starts_with(city)) {
            let mut columns=line.split('\t');let _=columns.next();
            let (Some(label),Some(country),Some(admin),Some(lat),Some(lon))=(columns.next(),columns.next(),columns.next(),columns.next(),columns.next()) else {continue};
            if !area.is_empty() && !(label.split_once(',').is_some_and(|(_,s)|s.to_lowercase().contains(area))
                || country.eq_ignore_ascii_case(area) || admin.eq_ignore_ascii_case(area)){continue}
            if results.iter().any(|c:&City| c.label==label && c.country==country){continue}
            let zone=columns.next().unwrap_or("");
            let (Ok(lat),Ok(lon))=(lat.parse(),lon.parse()) else {continue};
            results.push(City{label:label.into(),country:country.into(),lat,lon,zone:zone.into()});
            if results.len()>=8 {break}
        }
    };
    try_query(city,area);
    if !query.contains(',') && let Some((name,area))=query.rsplit_once(' ') {try_query(name,area);}
    results.truncate(8);
    results
}

pub fn nearby_timezone(country:&str,lat:f64,lon:f64)->String {
    // Called once on the lookup task for international postcodes. City choices
    // and US point responses carry their own time zone directly.
    let mut nearest=1.0;
    let mut zone="";
    for line in include_str!("cities.tsv").lines() {
        let mut cols=line.split('\t').skip(2);
        if cols.next()!=Some(country) {continue}
        let _admin=cols.next();
        let (Some(y),Some(x),Some(tz))=(cols.next(),cols.next(),cols.next()) else {continue};
        let (Ok(y),Ok(x))=(y.parse::<f64>(),x.parse::<f64>()) else {continue};
        let dist=(y-lat).powi(2)+((x-lon)*lat.to_radians().cos()).powi(2);
        if dist<nearest {nearest=dist;zone=tz;}
    }
    zone.to_owned()
}
