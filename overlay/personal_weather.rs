//! Personal ZIP weather. All outputs are local draw settings.
use super::{Precipitation, WeatherSettings};
use super::cities::City;
use std::sync::Arc;
use chrono::{DateTime, Datelike, Timelike, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode { Zip, Manual, Legacy }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clock { SecondLife, #[default] Zip }

/// ZIP overrides are saved apart from the manual sliders.
#[derive(Clone,Copy,Debug,PartialEq,Serialize,Deserialize)]
#[serde(default)]
pub struct ZipEffects {
    pub enabled:bool, pub quality:Option<super::WeatherQuality>,
    pub sky:bool, pub clouds:bool, pub shade:bool, pub atmosphere:bool,
    pub sun:bool, pub moon:bool, pub stars:bool,
    pub rain:bool, pub snow:bool, pub wind:bool, pub thunder:bool,
    pub cover:bool, pub puddles:bool, pub tracks:bool, pub avatars:bool,
}
impl Default for ZipEffects {
    fn default()->Self {
        Self {enabled:true,quality:None,sky:true,clouds:true,shade:true,atmosphere:true,sun:true,moon:true,stars:true,
              rain:true,snow:true,wind:true,thunder:true,cover:true,puddles:true,tracks:true,avatars:true}
    }
}
impl ZipEffects {
    pub fn level(&self, fallback:super::WeatherQuality)->Option<super::WeatherQuality> {
        self.enabled.then_some(self.quality.unwrap_or(fallback))
    }
    fn apply(self, mut w:WeatherSettings)->WeatherSettings {
        if !self.enabled {w=w.quiet();}
        w.quality=self.quality.unwrap_or(w.quality);
        w.aurora=false;
        if !(if w.precipitation==Precipitation::Snow {self.snow} else {self.rain}) {
            w.precipitation_on=false; w.amount=0.0;
        }
        w.thunder &= self.thunder && self.rain && w.precipitation_on;
        if !self.wind {w.wind_on=false;w.wind_min=0.0;w.wind_max=0.0;}
        w.manual_sky=self.enabled && self.sky;
        if !self.clouds {w.cloud_amount=0.0;}
        w.sky_lights=[self.sun,self.moon,self.stars].map(|on|if on {1.0}else{0.0});
        w.snow_settles=self.enabled && self.cover;
        w.snow_footprints=w.snow_settles && self.tracks;
        w.snow_on_avatars=self.enabled && self.avatars && self.snow;
        w.puddles=self.enabled && self.puddles;
        w.ice=w.puddles;
        w.snow_deep=false;
        w
    }
}

impl WeatherSettings {
    pub fn mode(&self) -> Mode {
        self.personal_mode.unwrap_or(if self.enabled || self.touched { Mode::Manual } else { Mode::Legacy })
    }
    /// Start an unconfigured profile in Twilight's own partly cloudy sky.
    /// Deliberate choices (including Legacy and disabled Manual) always win.
    pub fn start_twilight(&mut self) {
        if self.personal_mode.is_none() && !self.enabled && !self.touched && !self.manual_sky {
            self.personal_mode=Some(Mode::Manual);
            self.enabled=true;
            self.manual_sky=true;
            self.cloud_amount=0.36;
            self.precipitation_on=false;
            self.wind_on=false;
            self.thunder=false;
            self.aurora=false;
            self.sky_lights=[1.0;3];
        }
    }
    pub fn twilight_sky(&self) -> bool {
        match self.mode() {
            Mode::Zip => self.zip_effects.enabled && self.zip_effects.sky,
            Mode::Manual => self.enabled && self.manual_sky,
            Mode::Legacy => false,
        }
    }
    pub fn place_for_sky(&self, weather:&Personal) -> Option<(f64,f64)> {
        if !self.twilight_sky() || self.mode()!=Mode::Zip || self.zip_clock!=Clock::Zip {return None;}
        weather.location()
            .or_else(|| self.weather_city.as_ref().map(|city| (city.lat,city.lon)))
            .or_else(|| self.last_zip_sky.map(|(lat,lon,_)| (lat,lon)))
            .filter(|(lat,lon)|(-90.0..=90.0).contains(lat) && (-180.0..=180.0).contains(lon))
    }
    pub fn waiting_for_report(&self) -> Self {
        let mut w=self.quiet();
        w.cloud_amount=self.last_zip_sky.map_or(0.36,|(_,_,cloud)|cloud.clamp(0.0,1.0));
        self.zip_effects.apply(w)
    }
    pub fn quiet(&self) -> Self {
        let mut w = self.clone();
        w.enabled = false;
        w.touched = true;
        w.in_effect()
    }
}

/// Compose a fresh local sky. The shared environment contributes only
/// celestial directions when the user specifically wants its clock.
pub fn twilight_frame(
    now: DateTime<Utc>, place: Option<(f64,f64)>, clock: Option<&crate::world::eep::SkyFrame>
) -> crate::world::eep::SkyFrame {
    use crate::world::eep::{SkyFrame,cycle_position,DEFAULT_DAY_LENGTH,DEFAULT_DAY_OFFSET};
    use glam::{Quat,Vec3};
    let (sun,moon)=if let Some((lat,lon))=place {
        (solar(now,lat,lon),lunar(now,lat,lon))
    } else if let Some(sky)=clock {
        (sky.sun_direction(),sky.moon_direction())
    } else {
        // Twilight's own cycle while no place is chosen. No location lookup.
        let t=cycle_position(now.timestamp_millis() as f64/1000.0,DEFAULT_DAY_LENGTH,DEFAULT_DAY_OFFSET);
        let phase=std::f32::consts::TAU*(t-0.25);
        let d=Vec3::new(phase.cos(),0.24,phase.sin()).normalize();
        (d,-d)
    };
    let day=((sun.z+0.13)/0.40).clamp(0.0,1.0);
    let day=day*day*(3.0-2.0*day);
    let dusk=(1.0-(sun.z.abs()/0.23).min(1.0)).powi(2);
    let ambient=Vec3::new(0.215,0.244,0.325).lerp(Vec3::new(0.38,0.405,0.46),day);
    let beam=Vec3::new(0.48,0.58,0.78).lerp(Vec3::new(0.97,0.935,0.87),day);
    SkyFrame {
        sun_rotation:Quat::from_rotation_arc(Vec3::X,sun),
        moon_rotation:Quat::from_rotation_arc(Vec3::X,moon),
        ambient:ambient.lerp(Vec3::new(0.36,0.25,0.35),dusk),
        sunlight:beam.lerp(Vec3::new(1.0,0.60,0.39),dusk),
        blue_horizon:Vec3::new(0.435,0.515,0.695).lerp(Vec3::new(0.74,0.405,0.54),dusk),
        blue_density:Vec3::new(0.235,0.42,0.775),
        haze_density:0.56, haze_horizon:0.17,
        // Twilight's weather volume supplies clouds and their shadow once.
        cloud_scale:0.0, cloud_shadow:0.0, cloud_scroll_rate:glam::Vec2::ZERO,
        moon_brightness:0.65, star_brightness:250.0,
        ..SkyFrame::default()
    }
}

/// A visual estimate from the report. A positive season is local summer.
/// The annual tint is small in the tropics, and reverses south of the equator.
fn season(now:DateTime<Utc>,latitude:f64)->f32 {
    let year=if now.with_ordinal(366).is_some(){366.0}else{365.0};
    let phase=std::f64::consts::TAU*(now.ordinal() as f64-172.0)/year;
    (latitude.to_radians().sin()*phase.cos()) as f32
}
pub fn atmosphere(sky:&mut crate::world::eep::SkyFrame,now:DateTime<Utc>,lat:f64,
                  report:Option<&Report>,cloud:f32) {
    use glam::Vec3;
    let summer=season(now,lat);
    let daylight=((sky.sun_direction().z+0.11)/0.45).clamp(0.0,1.0);
    let (damp,precip,fog)=report.map_or((0.25,0.0,0.0),|r| {
        (((r.humidity-55.0)/45.0).clamp(0.0,1.0),r.rain.max(r.snow),r.fog)
    });
    let mist=(damp*0.27+precip*0.49+cloud*0.18).max(fog).clamp(0.0,1.0);
    let tint=Vec3::new(1.0+0.055*summer,1.0,1.0-0.07*summer);
    sky.haze_density=0.36+mist*0.72+fog*0.42;
    sky.haze_horizon=0.10+mist*0.36;
    sky.distance_multiplier=0.72+mist*0.65+fog*1.3;
    sky.blue_horizon=(sky.blue_horizon*tint).lerp(Vec3::new(0.61,0.65,0.73),mist*0.72);
    sky.blue_density=sky.blue_density.lerp(Vec3::new(0.42,0.49,0.60),mist*0.68);
    sky.sunlight*=tint*(1.0+daylight*summer*0.085)*(1.0-mist*0.16);
    sky.ambient*=tint*(1.0+daylight*summer*0.06)*(1.0-mist*0.10);
}

pub const COUNTRIES:&[(&str,&str)]=&[("US","United States"),("AU","Australia"),("AT","Austria"),("BR","Brazil"),("CA","Canada"),("FR","France"),("DE","Germany"),("IN","India"),("JP","Japan"),("MX","Mexico"),("NL","Netherlands"),("ES","Spain"),("CH","Switzerland"),("GB","United Kingdom")];

/// Editing the search field never edits the applied location.
#[derive(Clone)]
pub struct PlaceDraft {
    pub query:String, pub country:String, pub picked:Option<City>, pub matches:Vec<City>,
}
impl PlaceDraft {
    pub fn new(w:&WeatherSettings)->Self {
        let query=w.weather_city.as_ref().map_or_else(||w.zip_code.clone(),|c|c.label.clone());
        let country=if COUNTRIES.iter().any(|(c,_)| *c==w.zip_country.as_str()) {w.zip_country.clone()} else {"US".to_owned()};
        Self {query,country,picked:w.weather_city.clone(),matches:Vec::new()}
    }
    pub fn search(&mut self) {
        self.picked=None;
        self.matches=if self.query.trim().starts_with(|c:char|c.is_ascii_digit()) {vec![]} else {super::cities::search(&self.query)};
    }
    pub fn pick(&mut self,city:City) {
        self.query=city.label.clone();
        if COUNTRIES.iter().any(|(c,_)|*c==city.country.as_str()) {self.country=city.country.clone();}
        self.picked=Some(city);
        self.matches.clear();
    }
    fn city(&self)->Option<&City> {
        self.picked.as_ref().or_else(|| {
            let q=self.query.trim();
            self.matches.iter().find(|c|c.label.eq_ignore_ascii_case(q)).or_else(|| {
                if self.matches.len()!=1 {return None;}
                let c=&self.matches[0];
                let name=c.label.split(',').next().unwrap_or("").trim();
                let first=q.split(',').next().unwrap_or("").trim();
                (first.eq_ignore_ascii_case(name) || q.to_lowercase().starts_with(&(name.to_lowercase()+" "))).then_some(c)
            })
        })
    }
    fn postal(&self)->bool {
        self.query.bytes().any(|b|b.is_ascii_digit()) && postal_code(&self.country,&self.query).is_some()
    }
    pub fn ready(&self)->bool {self.city().is_some() || self.postal()}
    pub fn apply(&mut self,w:&mut WeatherSettings)->bool {
        if !self.ready(){return false;}
        let city=self.city().cloned();
        let country=city.as_ref().map_or_else(||self.country.clone(),|c|c.country.clone());
        let code=if city.is_some(){String::new()}else{self.query.trim().to_ascii_uppercase()};
        let changed=w.weather_city!=city || w.zip_country!=country || w.zip_code!=code;
        if changed {
            w.weather_city=city; w.zip_country=country; w.zip_code=code;
            w.last_zip_sky=None; w.zip_status.clear(); w.local_zone.clear();
        }
        *self=Self::new(w);
        changed
    }
}

pub fn postal_code(country:&str, raw:&str)->Option<String> {
    if !COUNTRIES.iter().any(|(c,_)|*c==country) {return None}
    let code=raw.trim().to_ascii_uppercase();
    if code.is_empty() || code.len()>12 || !code.bytes().all(|b|b.is_ascii_alphanumeric() || matches!(b,b'-'|b' ')){return None}
    let compact=code.replace(' ',"");
    match country {
        "US"=>valid_zip(&compact).then_some(compact),
        "CA"=>{let b=compact.as_bytes();if !matches!(b.len(),3|6) || !b.iter().enumerate().all(|(i,v)|if i%2==0 {v.is_ascii_alphabetic()} else {v.is_ascii_digit()}) {None} else {Some(compact[..3].into())}},
        "GB"=>{let n=compact.len();let b=compact.as_bytes();let outward=if n>=5 && b[n-3].is_ascii_digit() && b[n-2..].iter().all(u8::is_ascii_alphabetic){&compact[..n-3]}else{&compact};
            ((2..=4).contains(&outward.len()) && outward.as_bytes()[0].is_ascii_alphabetic() && outward.bytes().any(|v|v.is_ascii_digit())).then(||outward.to_owned())},
        "NL"=>{let b=compact.as_bytes(); (matches!(b.len(),4|6) && b[..4].iter().all(u8::is_ascii_digit) && b[4..].iter().all(u8::is_ascii_alphabetic)).then(||compact[..4].into())},
        _=>(compact.len()>=3).then_some(compact),
    }
}
pub fn valid_zip(zip: &str) -> bool { zip.len() == 5 && zip.bytes().all(|b| b.is_ascii_digit()) }

#[derive(Clone, Debug)]
struct Place { lat: f64, lon: f64, grid: String, zone:String, near_zone:bool, observation: Option<String>, global:bool, forecast:Option<(i64,Arc<Value>)> }
#[derive(Clone, Debug)]
pub struct Report {
    place: Place, pub cover: f32, fog:f32, temp: f32, humidity: f32, speed: f32, gust: f32,
    direction: f32, rain: f32, snow: f32, storm: bool, stamp: i64, until: i64, observed_at: Option<i64>, initial_ground: (f32,f32),
}

fn span(text: &str) -> Option<(i64,i64)> {
    let (start, duration) = text.split_once('/')?;
    let start = DateTime::parse_from_rfc3339(start).ok()?.timestamp();
    let mut value = 0i64;
    let mut seconds = 0i64;
    let mut clock = false;
    for c in duration.strip_prefix('P')?.chars() {
        if c == 'T' { clock = true; continue; }
        if let Some(n) = c.to_digit(10) { value = value.checked_mul(10)?.checked_add(n as i64)?; continue; }
        let scale = match (clock, c) { (false,'D') => 86400, (true,'H') => 3600, (true,'M') => 60, (true,'S') => 1, _ => return None };
        seconds = seconds.checked_add(value.checked_mul(scale)?)?;
        value = 0;
    }
    (value == 0 && seconds > 0).then_some((start, start.checked_add(seconds)?))
}
fn sample<'a>(grid: &'a Value, key: &str, now: i64) -> Option<(&'a Value,i64,i64)> {
    grid[key]["values"].as_array()?.iter().find_map(|row| {
        let (start,end) = span(row["validTime"].as_str()?)?;
        (start <= now && now < end).then_some((&row["value"],start,end))
    })
}
fn number(grid: &Value, key: &str, now: i64) -> Option<f32> { sample(grid,key,now)?.0.as_f64().map(|v|v as f32) }
fn rate(grid: &Value, key: &str, now: i64) -> f32 {
    sample(grid,key,now).and_then(|(v,a,b)|Some(v.as_f64()? as f32 * 3600.0 / (b-a) as f32)).unwrap_or(0.0)
}

impl Report {
    fn from_grid(place: Place, grid: &Value, now: i64) -> Result<Self,String> {
        let missing = || "Forecast does not cover this time".to_owned();
        let temp = number(grid,"temperature",now).ok_or_else(missing)?;
        let clouds = number(grid,"skyCover",now).ok_or_else(missing)?;
        let (weather, _, until) = sample(grid,"weather",now).ok_or_else(missing)?;
        let mut rain = 0.0f32;
        let mut snow = 0.0f32;
        let mut storm = false;
        for row in weather.as_array().ok_or_else(missing)? {
            let kind = row["weather"].as_str().unwrap_or("");
            let strength = match row["intensity"].as_str() {Some("heavy") => 0.95, Some("light")|Some("very_light") => 0.25, _ => 0.55};
            if kind.contains("snow") || matches!(kind,"sleet"|"ice_pellets") { snow = snow.max(strength); }
            if kind.contains("rain") || kind.contains("drizzle") || kind == "thunderstorms" { rain = rain.max(strength); }
            storm |= kind == "thunderstorms";
        }
        if rain > 0.0 { rain = rain.max((rate(grid,"quantitativePrecipitation",now)/8.0).clamp(0.0,1.0)); }
        if snow > 0.0 { snow = snow.max((rate(grid,"snowfallAmount",now)/18.0).clamp(0.0,1.0)); }
        let wind = |key| {
            let value = number(grid,key,now)?;
            Some(match grid[key]["uom"].as_str()? {
                "wmoUnit:km_h-1" => value / 3.6, "wmoUnit:m_s-1" => value,
                "wmoUnit:kt" => value * 0.514444, _ => return None,
            })
        };
        let speed = wind("windSpeed").ok_or_else(missing)?;
        Ok(Self {place, fog:number(grid,"visibility",now).map_or(0.0,|m|(1.0-m/10000.0).clamp(0.0,1.0)), cover:(clouds/100.0).clamp(0.0,1.0), temp, humidity:number(grid,"relativeHumidity",now).unwrap_or(70.0).clamp(0.0,100.0), speed, gust:wind("windGust").unwrap_or(speed).max(speed), direction:number(grid,"windDirection",now).unwrap_or(0.0), rain,snow,storm,stamp:now,until,observed_at:None,initial_ground:(0.0,0.0)})
    }
    fn observation(&mut self, data:&Value, now:i64) {
        let Some(at)=data["timestamp"].as_str().and_then(|s|DateTime::parse_from_rfc3339(s).ok()).map(|d|d.timestamp()) else {return};
        if !(0..=5400).contains(&(now-at)) {return}
        let value=|key:&str, unit:&str| (data[key]["unitCode"].as_str()==Some(unit)
            && !matches!(data[key]["qualityControl"].as_str(),Some("X"|"Q"|"B"))).then(|| data[key]["value"].as_f64().map(|x|x as f32)).flatten();
        let mut usable=false;
        if let Some(m)=value("visibility","wmoUnit:m"){self.fog=(1.0-m/10000.0).clamp(0.0,1.0);}
        if let Some(t)=value("temperature","wmoUnit:degC"){self.temp=t; usable=true;}
        if let Some(h)=value("relativeHumidity","wmoUnit:percent"){self.humidity=h.clamp(0.0,100.0);usable=true;}
        if let Some(w)=value("windSpeed","wmoUnit:km_h-1"){self.speed=(w/3.6).max(0.0);self.gust=value("windGust","wmoUnit:km_h-1").map_or(self.speed,|g|(g/3.6).max(self.speed));usable=true;}
        if let Some(d)=value("windDirection","wmoUnit:degree_(angle)"){self.direction=d;}
        if let Some(cover)=data["cloudLayers"].as_array().and_then(|rows| rows.iter().filter_map(|r|match r["amount"].as_str()?{
            "CLR"|"SKC" => Some(0.0_f32), "FEW"=>Some(0.20),"SCT"=>Some(0.44),"BKN"=>Some(0.76),"OVC"|"VV"=>Some(1.0),_=>None}).reduce(f32::max)) {
            self.cover=cover;usable=true;
        }
        if let Some(rows)=data["presentWeather"].as_array()
            && (!rows.is_empty() || data["rawMessage"].as_str().is_some_and(|s|!s.is_empty()) || data["textDescription"].as_str().is_some_and(|s|!s.is_empty())) {
            self.rain=0.0;self.snow=0.0;self.storm=false;
            for row in rows {
                let kind=row["weather"].as_str().unwrap_or("");
                let amount=match row["intensity"].as_str(){Some("heavy")=>0.95,Some("light")=>0.25,_=>0.55};
                if kind.contains("snow") || kind.contains("ice_pellet"){self.snow=self.snow.max(amount);}
                if kind.contains("rain") || kind.contains("drizzle"){self.rain=self.rain.max(amount);}
                self.storm |= row["modifier"].as_str()==Some("thunderstorms") || kind.contains("thunder");
            }
            usable=true;
        }
        if usable {self.observed_at=Some(at);}
    }
    fn ground(&self, snow:&mut f32, water:&mut f32, hours:f32) {
        let melt=(self.temp.max(0.0)*1.2*hours).min(*snow);
        *snow=(*snow+self.snow*12.0*hours-melt).clamp(0.0,250.0);
        let dry=if self.temp>0.0 {(0.12+0.055*self.temp+0.04*self.speed)*(1.05-self.humidity/100.0)*(1.4-0.6*self.cover)} else {0.0};
        *water=(*water+(self.rain*8.0-dry)*hours+melt/10.0).clamp(0.0,6.0);
    }
    pub fn draw(&self, manual: &WeatherSettings) -> WeatherSettings {
        let mut w = manual.clone();
        w.enabled=true; w.touched=true; w.precipitation_on=self.rain.max(self.snow)>0.0;
        w.precipitation=if self.snow>0.0 && (self.rain==0.0 || self.temp<=1.0) { Precipitation::Snow } else { Precipitation::Rain };
        w.amount=if w.precipitation==Precipitation::Snow {self.snow} else {self.rain};
        w.wind_on=self.gust>0.0; w.wind_follow_region=false; w.wind_min=(self.speed/25.0).clamp(0.0,1.0);
        w.wind_max=(self.gust/25.0).clamp(w.wind_min,1.0); w.wind_from=self.direction;
        w.thunder=self.storm; w.manual_temperature=true; w.temperature_c=self.temp;
        w.manual_sky=true; w.cloud_amount=self.cover; w.sky_lights=[1.0;3];
        if manual.mode()==Mode::Zip {manual.zip_effects.apply(w)} else {w}
    }
    fn summary(&self) -> String {
        let kind=if self.snow>0.0 {"Snow"} else if self.storm {"Thunderstorms"} else if self.rain>0.0 {"Rain"} else {"No precipitation"};
        let source=if self.place.global {"MET Norway forecast"} else if self.observed_at.is_some() {"NWS observation"} else {"NWS forecast"};
        format!("{kind} · {:.0} °F / {:.1} °C · wind {:.0} mph · clouds {:.0}% · {source} at {} UTC",
            self.temp*1.8+32.0,self.temp,self.speed*2.237,self.cover*100.0,
            DateTime::<Utc>::from_timestamp(self.observed_at.unwrap_or(self.stamp),0).unwrap_or_default().format("%H:%M"))
    }
}

// NOAA fractional-year solar approximation, east/north/up in the local world.
// Apparent horizon includes the Sun's radius and normal atmospheric refraction.
pub fn solar(now: DateTime<Utc>, lat: f64, lon: f64) -> glam::Vec3 {
    let minutes=(now.num_seconds_from_midnight() as f64)/60.0;
    let year_days=if now.with_ordinal(366).is_some() {366.0} else {365.0};
    let g=std::f64::consts::TAU/year_days*(now.ordinal0() as f64+minutes/1440.0-0.5);
    let eq=229.18*(0.000075+0.001868*g.cos()-0.032077*g.sin()-0.014615*(2.0*g).cos()-0.040849*(2.0*g).sin());
    let d=0.006918-0.399912*g.cos()+0.070257*g.sin()-0.006758*(2.0*g).cos()+0.000907*(2.0*g).sin()-0.002697*(3.0*g).cos()+0.00148*(3.0*g).sin();
    let h=((minutes+eq+4.0*lon)/4.0-180.0).to_radians();
    let l=lat.to_radians();
    let east=-d.cos()*h.sin();
    let north=l.cos()*d.sin()-l.sin()*d.cos()*h.cos();
    let alt=(l.sin()*d.sin()+l.cos()*d.cos()*h.cos()).clamp(-1.0,1.0).asin();
    let visible_alt=alt+0.833f64.to_radians()*(-((alt.to_degrees()+0.833)/7.0).powi(2)).exp();
    let az=east.atan2(north);
    glam::Vec3::new((visible_alt.cos()*az.sin()) as f32,(visible_alt.cos()*az.cos()) as f32,visible_alt.sin() as f32)
}

// Principal Meeus lunar terms. Convert ecliptic coordinates to topocentric
// east/north/up, including the Moon's appreciable horizontal parallax.
pub fn lunar(now:DateTime<Utc>, latitude:f64, longitude:f64)->glam::Vec3 {
    let days=now.timestamp() as f64/86400.0-10957.5;
    let angle=|base:f64,rate:f64|(base+rate*days).rem_euclid(360.0).to_radians();
    let l=angle(218.31645,13.17639648);
    let d=angle(297.85019,12.19074912);
    let m=angle(357.52911,0.98560028);
    let a=angle(134.96340,13.06499295);
    let f=angle(93.27210,13.22935024);
    let lambda=l+(6.289*a.sin()+1.274*(2.0*d-a).sin()+0.658*(2.0*d).sin()+0.214*(2.0*a).sin()
        -0.186*m.sin()-0.114*(2.0*f).sin()+0.059*(2.0*d-2.0*a).sin()+0.057*(2.0*d-m-a).sin()).to_radians();
    let beta=(5.128*f.sin()+0.280*(a+f).sin()+0.277*(a-f).sin()+0.173*(2.0*d-f).sin()
        +0.055*(2.0*d-a+f).sin()+0.046*(2.0*d-a-f).sin()+0.033*(2.0*d+f).sin()).to_radians();
    let distance=385001.0-20905.0*a.cos()-3699.0*(2.0*d-a).cos()-2956.0*(2.0*d).cos()-570.0*(2.0*a).cos();
    let eps=(23.4393-0.00000036*days).to_radians();
    let x=beta.cos()*lambda.cos();let y=beta.cos()*lambda.sin()*eps.cos()-beta.sin()*eps.sin();
    let z=beta.cos()*lambda.sin()*eps.sin()+beta.sin()*eps.cos();
    let sidereal=angle(280.46061837+longitude,360.98564736629);
    let lat=latitude.to_radians();let meridian=x*sidereal.cos()+y*sidereal.sin();
    let east=-x*sidereal.sin()+y*sidereal.cos();
    let north=z*lat.cos()-meridian*lat.sin();
    let up=z*lat.sin()+meridian*lat.cos()-6371.0/distance;
    glam::Vec3::new(east as f32,north as f32,up as f32).normalize()
}

async fn get(c:&Client,url:&str) -> Result<Value,String> {
    let mut res=c.get(url).send().await.map_err(|_|"Weather service unavailable")?.error_for_status().map_err(|e| {
        if e.status()==Some(reqwest::StatusCode::NOT_FOUND) {"No weather coverage for this location"} else {"Weather service unavailable"}
    })?;
    let mut bytes=Vec::new();
    while let Some(part)=res.chunk().await.map_err(|_|"Incomplete weather report")? {
        if bytes.len()+part.len()>8*1024*1024 {return Err("Weather report too large".into())}
        bytes.extend_from_slice(&part);
    }
    serde_json::from_slice(&bytes).map_err(|_|"Weather service sent an unreadable report".into())
}
fn international(place:Place, root:&Value, now:i64)->Result<Report,String> {
    let rows=root["properties"]["timeseries"].as_array().ok_or("Missing international forecast")?;
    let (row,stamp)=rows.iter().rev().find_map(|r|{
        let t=DateTime::parse_from_rfc3339(r["time"].as_str()?).ok()?.timestamp();
        (t<=now && now-t<10800).then_some((r,t))
    }).ok_or("International forecast has expired")?;
    let data=&row["data"];let d=&data["instant"]["details"];
    let value=|k:&str|d[k].as_f64().map(|x|x as f32);
    let h=if data["next_1_hours"].is_object(){&data["next_1_hours"]}else{&data["next_6_hours"]};
    let symbol=h["summary"]["symbol_code"].as_str().unwrap_or("");
    let wet=h["details"]["precipitation_amount"].as_f64().unwrap_or(0.0) as f32 / if data["next_1_hours"].is_object(){1.0}else{6.0};
    let temp=value("air_temperature").ok_or("Missing international air temperature")?;
    let snowing=symbol.contains("snow") || symbol.contains("sleet") || (symbol.is_empty() && temp<=0.0);
    let amount=if wet>0.0 || symbol.contains("rain") || symbol.contains("snow") || symbol.contains("sleet") {
        (wet/7.0).max(if symbol.contains("heavy"){0.8}else if symbol.contains("light"){0.22}else{0.4}).min(1.0)
    }else{0.0};
    let speed=value("wind_speed").ok_or("Missing international wind report")?;
    Ok(Report {place,fog:(value("fog_area_fraction").unwrap_or(if symbol.contains("fog"){85.0}else{0.0})/100.0).clamp(0.0,1.0),cover:(value("cloud_area_fraction").ok_or("Missing international cloud report")?/100.0).clamp(0.0,1.0),
        temp,humidity:value("relative_humidity").unwrap_or(70.0),speed,gust:value("wind_speed_of_gust").unwrap_or(speed).max(speed),direction:value("wind_from_direction").unwrap_or(0.0),
        rain:if snowing{0.0}else{amount},snow:if snowing{amount}else{0.0},storm:symbol.contains("thunder"),stamp:now,until:stamp+3600,observed_at:None,initial_ground:(0.0,0.0)})
}
async fn fetch(country:String, zip:String, city:Option<City>, cached:Option<Place>) -> Result<Report,String> {
    let c=Client::builder().timeout(Duration::from_secs(18)).redirect(reqwest::redirect::Policy::none())
        .user_agent("TwilightViewer/Nightly11 (https://github.com/StarlightKawaii/Twilight-Viewer/issues)")
        .build().map_err(|_|"Could not start weather lookup")?;
    let mut place=if let Some(p)=cached {p} else {
        let city_zone=city.as_ref().map(|c|c.zone.clone());
        let (lat,lon)=if let Some(city)=city {(city.lat,city.lon)} else {
            let places=get(&c,&format!("https://api.zippopotam.us/{}/{zip}",country.to_ascii_lowercase())).await?;
            let point=&places["places"][0];
            let coord=|key:&str,max:f64|point[key].as_str()?.parse::<f64>().ok().filter(|x|x.is_finite() && x.abs()<=max);
            (coord("latitude",90.0).ok_or("Postal location unavailable")?,coord("longitude",180.0).ok_or("Postal location unavailable")?)
        };
        if !lat.is_finite() || !lon.is_finite() || lat.abs()>90.0 || lon.abs()>180.0 {return Err("Invalid location".into())}
        if country!="US" {
            Place {lat,lon,near_zone:city_zone.is_none(),zone:city_zone.unwrap_or_else(||super::cities::nearby_timezone(&country,lat,lon)),grid:format!("https://api.met.no/weatherapi/locationforecast/2.0/compact?lat={lat:.4}&lon={lon:.4}"),observation:None,global:true,forecast:None}
        } else {
            let points=get(&c,&format!("https://api.weather.gov/points/{lat:.4},{lon:.4}")).await?;
            let grid=points["properties"]["forecastGridData"].as_str().filter(|x|x.starts_with("https://api.weather.gov/gridpoints/")).ok_or("No NWS coverage for this location")?;
            let stations=get(&c,&format!("{grid}/stations")).await.ok();
            let station=stations.as_ref().and_then(|d|d["observationStations"].as_array()).and_then(|rows| {
                let mut choices=rows.iter().take(6).filter_map(Value::as_str).filter_map(|s|s.strip_prefix("https://api.weather.gov/stations/"))
                    .filter(|id|!id.is_empty() && id.bytes().all(|b|b.is_ascii_alphanumeric()));
                choices.clone().find(|id|id.len()==4 && id.bytes().all(|b|b.is_ascii_uppercase())).or_else(||choices.next())
            });
            Place {lat,lon,near_zone:false,zone:points["properties"]["timeZone"].as_str().map(str::to_owned).or(city_zone).unwrap_or_default(),grid:grid.into(),observation:station.map(|id|format!("https://api.weather.gov/stations/{id}/observations/latest")),global:false,forecast:None}
        }
    };
    if place.global {
        let now=Utc::now().timestamp();
        if place.forecast.as_ref().is_none_or(|(at,_)|now-*at>=10800) {
            let forecast=Arc::new(get(&c,&place.grid).await?);
            place.forecast=Some((now,forecast));
        }
        let series=place.forecast.as_ref().unwrap().1.clone();
        return international(place,&series,now);
    }
    let grid=get(&c,&place.grid).await?;
    let now=Utc::now().timestamp();
    let properties=&grid["properties"];
    let mut report=Report::from_grid(place.clone(),properties,now)?;
    let (mut snow,mut water)=(0.0,0.0);
    for half_hour in (1..=24).rev() {
        if let Ok(earlier)=Report::from_grid(place.clone(),properties,now-half_hour*1800) {
            earlier.ground(&mut snow,&mut water,0.5);
        }
    }
    report.initial_ground=(snow,water);
    if let Some(url)=&place.observation && let Ok(obs)=get(&c,url).await {report.observation(&obs["properties"],now);}
    Ok(report)
}

#[derive(Default)]
pub struct Personal {
    zip:String, country:String, city:Option<City>, code:Option<String>, pending:Option<Receiver<Result<Report,String>>>, next:Option<Instant>,
    last_place:Option<Place>,
    pub report:Option<Report>, pub status:String, last_tick:Option<Instant>,
    pub snow_mm:f32, pub water_mm:f32,
}
impl Personal {
    pub fn location(&self)->Option<(f64,f64)> {
        self.report.as_ref().map(|r|(r.place.lat,r.place.lon)).or_else(||self.last_place.as_ref().map(|p|(p.lat,p.lon))).or_else(||self.city.as_ref().map(|c|(c.lat,c.lon)))
    }
    pub fn zone(&self)->(&str,bool) {
        if let Some(p)=self.report.as_ref().map(|r|&r.place).or(self.last_place.as_ref()) {(&p.zone,p.near_zone)}
        else {self.city.as_ref().map_or(("",false),|c|(c.zone.as_str(),false))}
    }
    pub fn poll(&mut self, country:&str, zip:&str, city:Option<&City>, rt:&Handle, now:Instant) {
        let country=city.map_or(country,|c|c.country.as_str());
        if self.zip!=zip || self.country!=country || self.city.as_ref()!=city {
            *self=Self {zip:zip.into(),country:country.into(),city:city.cloned(),code:postal_code(country,zip),..Self::default()};
        }
        if self.code.is_none() && self.city.is_none() {return}
        if let Some(rx)=&self.pending {
            let reply=match rx.try_recv() { Ok(r)=>Some(r), Err(TryRecvError::Empty)=>None, Err(TryRecvError::Disconnected)=>Some(Err("Weather lookup interrupted".into())) };
            if let Some(r)=reply {
                self.pending=None;
                let seconds=match r { Ok(report)=>{self.last_place=Some(report.place.clone());if self.report.is_none() && self.last_tick.is_none_or(|_| self.snow_mm==0.0 && self.water_mm==0.0) {(self.snow_mm,self.water_mm)=report.initial_ground;} self.status=report.summary(); let ttl=(report.until-Utc::now().timestamp()).clamp(60,600);self.report=Some(report);ttl as u64},
                    Err(error)=>{self.status=if self.report.is_some() {format!("{error} · using last forecast; retrying")} else {format!("{error} · retrying")};120} };
                self.next=Some(now+Duration::from_secs(seconds));
            }
        }
        if self.report.as_ref().is_some_and(|r|Utc::now().timestamp()>r.until.min(r.stamp+1800)) {
            self.report=None; self.status="Forecast expired · waiting for fresh weather".into();
        }
        if self.pending.is_none() && self.next.is_none_or(|n|now>=n) {
            if self.report.is_none(){self.status="Checking the ZIP forecast…".into();}
            let (tx,rx)=mpsc::channel(); self.pending=Some(rx);
            let zip=self.code.clone().unwrap_or_default();let country=self.country.clone();let city=self.city.clone();let place=self.last_place.clone();
            rt.spawn(async move {let _=tx.send(fetch(country,zip,city,place).await);});
        }
        self.advance(now);
    }
    pub fn last_tick_paused(&mut self) {
        self.last_tick=Some(Instant::now());
    }
    pub fn advance(&mut self, now:Instant) {
        // Accumulate enough elapsed time for a light fall to increment
        // even a deep f32 snow pack at high frame rates.
        if self.last_tick.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(250)) {return}
        let hours=self.last_tick.replace(now).map_or(0.0,|t|now.saturating_duration_since(t).as_secs_f32().min(900.0)/3600.0);
        if let Some(r)=&self.report {
            r.ground(&mut self.snow_mm,&mut self.water_mm,hours);
        }
    }
    pub fn demo(&mut self, scenario:&str, frame:u64) {
        if self.report.is_some() && scenario!="flurries" {return}
        let snow=scenario!="rain" && scenario!="night";
        let clear=scenario=="night";
        let mut r=Report {fog:0.0,place:Place {lat:44.66,lon:-111.1,grid:String::new(),zone:"America/Denver".into(),near_zone:false,observation:None,global:false,forecast:None},cover:if clear {0.06} else if snow {0.86} else {0.72},temp:if snow {-4.0} else {8.0},humidity:84.0,speed:4.6,gust:7.5,direction:248.0,rain:if snow || clear {0.0}else{0.65},snow:if snow {0.78}else{0.0},storm:false,stamp:Utc::now().timestamp(),until:i64::MAX,observed_at:None,initial_ground:(0.0,0.0)};
        self.snow_mm=if snow {175.0}else{0.0};
        self.water_mm=if snow || clear {0.0}else{3.5};
        if scenario=="flurries" {
            // Offline replay, independent of frame rate or repeated draws.
            r.place.lat=63.88; r.place.lon=-160.79; r.place.zone="America/Anchorage".into();
            r.cover=1.0; r.temp=-13.9; r.speed=2.24; r.gust=2.24; r.snow=0.25;
            self.snow_mm=0.0;
            let falling=frame.saturating_sub(650).min(120) as f32 * 7.5;
            r.ground(&mut self.snow_mm, &mut self.water_mm, falling / 3600.0);
            if !(650..770).contains(&frame) {r.snow=0.0;}
            if frame>=770 {
                r.ground(&mut self.snow_mm, &mut self.water_mm, (frame-770).min(110) as f32 / 55.0);
            }
            if frame>=880 {
                r.temp=5.0;
                r.ground(&mut self.snow_mm, &mut self.water_mm, (frame-880) as f32 / 240.0);
            }
        }
        self.status=format!("Offline sample · {}",r.summary());
        self.report=Some(r);
    }
}

pub fn check_offline() -> anyhow::Result<()> {
    use anyhow::ensure;
    use serde_json::json;
    ensure!(valid_zip("00501") && !valid_zip("1234") && !valid_zip("１２３４５"));
    let t = DateTime::parse_from_rfc3339("2026-06-21T12:00:00Z")?.timestamp();
    let value=|v:Value| json!({"values":[{"validTime":"2026-06-21T10:00:00Z/PT3H","value":v}]});
    let mut g=json!({});
    for (key,n) in [("temperature",6),("skyCover",81),("relativeHumidity",50),("windSpeed",36),("windGust",54),("windDirection",270)] {
        g[key]=value(json!(n));
    }
    g["windSpeed"]["uom"]=json!("wmoUnit:km_h-1");
    g["windGust"]["uom"]=json!("wmoUnit:km_h-1");
    g["weather"]=value(json!([{"weather":"rain_showers","intensity":"moderate"}]));
    let place=Place{lat:45.5,lon:-122.6,grid:String::new(),zone:"America/Denver".into(),near_zone:false,observation:None,global:false,forecast:None};
    let mut r=Report::from_grid(place.clone(),&g,t).map_err(anyhow::Error::msg)?;
    let mut observed=r.clone();
    let obs=json!({"timestamp":"2026-06-21T11:55:00Z","temperature":{"unitCode":"wmoUnit:degC","value":-1.5},"presentWeather":[{"weather":"snow","intensity":"light"}],"cloudLayers":[{"amount":"OVC"}]});
    observed.observation(&obs,t+7200);ensure!(observed.observed_at.is_none());
    observed.observation(&obs,t);ensure!(observed.observed_at.is_some() && observed.cover==1.0 && observed.snow>0.0 && observed.rain==0.0 && observed.temp<0.0);
    // A light NWS snow report, then two cold hours without new snow.
    let mut flurries=observed.clone();
    flurries.temp=-13.9; flurries.speed=2.24;
    let (mut dust,mut water)=(0.0,0.0);
    flurries.ground(&mut dust,&mut water,1.0/60.0);
    ensure!((dust-0.05).abs()<0.00001 && water==0.0);
    flurries.ground(&mut dust,&mut water,14.0/60.0);
    ensure!((dust-0.75).abs()<0.00001 && water==0.0);
    flurries.snow=0.0;
    let held=dust;
    flurries.ground(&mut dust,&mut water,2.0);
    ensure!(dust==held && water==0.0);
    flurries.temp=0.0;
    flurries.ground(&mut dust,&mut water,1.0);
    ensure!(dust==held && water==0.0);
    flurries.temp=5.0;
    flurries.ground(&mut dust,&mut water,0.125);
    ensure!(dust < 0.00001 && water>0.0);
    println!("Light snow at 7 F: 0.05 mm after 1 minute, {held:.2} mm after 15 minutes. Cold hold and thaw passed.");
    let mut settings=WeatherSettings::default();
    ensure!(settings.mode()==Mode::Legacy);
    settings.personal_mode=Some(Mode::Manual);
    settings.enabled=true;
    let original=settings.clone();
    let draw=r.draw(&settings);
    ensure!(settings==original && draw.precipitation==Precipitation::Rain && draw.rain()>0.0);
    ensure!(draw.wind_from==270.0 && (draw.wind_min-0.4).abs()<0.001 && (r.cover-0.81).abs()<0.001);
    ensure!(Report::from_grid(place.clone(),&g,t+7200).is_err());
    g["temperature"]=value(json!(-6));g["weather"]=value(json!([{"weather":"snow","intensity":"heavy"}]));
    let frozen=Report::from_grid(place,&g,t).map_err(anyhow::Error::msg)?;
    let falling=frozen.draw(&settings); ensure!(falling.snowing() && falling.fall()>0.8);
    let time=Instant::now();let mut run=Personal {report:Some(frozen),last_tick:Some(time),..Default::default()};
    run.advance(time+Duration::from_secs(900)); ensure!(run.snow_mm>0.0 && run.water_mm==0.0);
    run.snow_mm=0.5;let before=run.snow_mm;r.rain=0.0;r.snow=0.0;r.temp=20.0;run.water_mm=5.0;run.report=Some(r);
    run.advance(time+Duration::from_secs(1800));ensure!(run.snow_mm<before && run.water_mm<5.0);
    let stamp=|s|DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc);
    ensure!(solar(stamp("2026-06-21T12:10:00Z"),45.5,-122.6).z<0.0);
    ensure!(solar(stamp("2026-06-21T12:35:00Z"),45.5,-122.6).z>0.0);
    ensure!(solar(stamp("2026-06-22T03:50:00Z"),45.5,-122.6).z>0.0);
    ensure!(solar(stamp("2026-06-22T04:20:00Z"),45.5,-122.6).z<0.0);
    for (date,sign) in [("2026-12-09T00:52:00Z",1.0),("2026-12-24T01:28:00Z",-1.0)] {
        let at=stamp(date);
        ensure!(solar(at,45.5,-122.6).dot(lunar(at,45.5,-122.6))*sign>0.97);
    }
    ensure!(postal_code("GB","sw1a 1aa").as_deref()==Some("SW1A") && postal_code("CA","M5V 2T6").as_deref()==Some("M5V"));
    let cities=super::cities::search("Portland, Oregon");
    ensure!(cities.iter().any(|v|v.country=="US" && (v.lat-45.52).abs()<0.1));
    ensure!(super::cities::search("Lyon, France").iter().any(|v|v.country=="FR"));
    let mut place=run.report.as_ref().unwrap().place.clone();place.global=true;
    let data=json!({"properties":{"timeseries":[{"time":"2026-06-21T12:00:00Z","data":{"instant":{"details":{"air_temperature":-2.0,"cloud_area_fraction":96.0,"wind_speed":5.0,"wind_from_direction":245.0}},"next_1_hours":{"summary":{"symbol_code":"snow"},"details":{"precipitation_amount":0.75}}}}]}});
    let international=international(place,&data,t).map_err(anyhow::Error::msg)?;
    ensure!(international.snow>0.0 && international.cover>0.95 && international.direction==245.0);
    ensure!(!settings.quiet().enabled && settings.quiet().fall()==0.0);
    // Replay the same place against radically different parcel skies.
    let at=stamp("2026-12-10T05:25:00Z");
    let mut a=crate::world::eep::SkyFrame::with_sun(glam::Vec3::Z);
    let mut b=crate::world::eep::SkyFrame::with_sun(glam::Vec3::NEG_Z);
    a.gamma=3.0; a.ambient=glam::Vec3::X;
    b.gamma=0.4; b.haze_density=4.0; b.ambient=glam::Vec3::Y;
    let mut defaults=WeatherSettings::default();
    let mut disabled=defaults.clone();
    disabled.touched=true;
    disabled.start_twilight();
    ensure!(!disabled.twilight_sky() && !disabled.enabled);
    defaults.start_twilight();
    ensure!(defaults.twilight_sky() && defaults.mode()==Mode::Manual && defaults.in_effect().fall()==0.0);
    let mut zip=WeatherSettings::default();
    zip.personal_mode=Some(Mode::Zip);
    let mut draft=PlaceDraft::new(&zip);
    draft.query="99684".into();draft.search();
    ensure!(draft.ready() && zip.zip_code.is_empty() && draft.apply(&mut zip));
    zip.last_zip_sky=Some((63.88,-160.79,1.0));
    let idle=Personal::default();
    let place=zip.place_for_sky(&idle);
    ensure!(place.is_some() && zip.waiting_for_report().cloud_amount==1.0);
    let sky_a=twilight_frame(at,place,Some(&a));
    let sky_b=twilight_frame(at,place,Some(&b));
    ensure!(sky_a.sun_direction().z<0.0 && sky_a.sun_rotation==sky_b.sun_rotation);
    ensure!(sky_a.moon_rotation==sky_b.moon_rotation && sky_a.ambient==sky_b.ambient
            && sky_a.gamma==sky_b.gamma && sky_a.haze_density==sky_b.haze_density);
    let mut overcast=sky_a;
    atmosphere(&mut overcast,at,63.88,Some(&observed),1.0);
    ensure!(overcast.haze_density!=sky_a.haze_density && overcast.ambient!=sky_a.ambient);
    ensure!(season(at,63.88)<0.0 && season(at,-63.88)>0.0 && season(stamp("2026-06-21T12:00:00Z"),63.88)>0.0);
    zip.zip_clock=Clock::SecondLife;
    ensure!(zip.place_for_sky(&idle).is_none() && twilight_frame(at,None,Some(&a)).sun_direction().z>0.99);
    zip.zip_clock=Clock::Zip;
    zip.zip_effects.sky=false;
    ensure!(!zip.twilight_sky() && zip.place_for_sky(&idle).is_none() && observed.draw(&zip).fall()>0.0);
    zip.zip_effects.sky=true;
    zip.zip_effects.snow=false;zip.zip_effects.wind=false;zip.zip_effects.clouds=false;
    zip.zip_effects.cover=false;zip.zip_effects.stars=false;
    zip.zip_effects.quality=Some(super::WeatherQuality::Low);
    let selected=observed.draw(&zip);
    ensure!(selected.fall()==0.0 && selected.wind_range()==(0.0,0.0) && !selected.snow_settles);
    ensure!(selected.sky_lights==[1.0,1.0,0.0] && selected.cloud_amount==0.0 && selected.quality==super::WeatherQuality::Low);
    let mut restored:WeatherSettings=serde_json::from_str(&serde_json::to_string(&zip)?)?;
    restored.start_twilight();
    ensure!(restored.zip_effects==zip.zip_effects && restored.place_for_sky(&idle)==place && restored.zip_code=="99684");
    restored.zip_effects.enabled=false;
    ensure!(!restored.twilight_sky() && observed.draw(&restored).fall()==0.0);
    let mut edit=PlaceDraft::new(&restored);
    edit.query="Lyon, France".into();edit.search();
    let city=edit.matches.iter().find(|c|c.country=="FR").unwrap().clone();
    edit.pick(city);
    ensure!(restored.zip_code=="99684" && restored.weather_city.is_none());
    ensure!(edit.apply(&mut restored) && restored.zip_code.is_empty() && restored.last_zip_sky.is_none());
    restored.personal_mode=Some(Mode::Legacy);restored.start_twilight();
    ensure!(!restored.twilight_sky() && restored.mode()==Mode::Legacy);
    println!("Twilight sky: parcel isolation, seasonal lighting, shared clock, city/ZIP Apply and saved switches passed");
    println!("Nightly 11 personal weather checks passed");
    Ok(())
}
