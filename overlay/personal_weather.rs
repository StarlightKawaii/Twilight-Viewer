//! Personal ZIP weather. All outputs are local draw settings.
use super::{Precipitation, WeatherSettings};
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
pub enum Clock { #[default] SecondLife, Zip }

impl WeatherSettings {
    pub fn mode(&self) -> Mode {
        self.personal_mode.unwrap_or(if self.enabled || self.station_follow || self.touched { Mode::Manual } else { Mode::Legacy })
    }
    pub fn quiet(&self) -> Self {
        let mut w = self.clone();
        w.enabled = false;
        w.touched = true;
        w.in_effect()
    }
}

pub fn valid_zip(zip: &str) -> bool { zip.len() == 5 && zip.bytes().all(|b| b.is_ascii_digit()) }

#[derive(Clone, Debug)]
struct Place { lat: f64, lon: f64, grid: String }
#[derive(Clone, Debug)]
pub struct Report {
    place: Place, pub cover: f32, temp: f32, humidity: f32, speed: f32, gust: f32,
    direction: f32, rain: f32, snow: f32, storm: bool, stamp: i64, until: i64,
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
        Ok(Self {place, cover:(clouds/100.0).clamp(0.0,1.0), temp, humidity:number(grid,"relativeHumidity",now).unwrap_or(70.0).clamp(0.0,100.0), speed, gust:wind("windGust").unwrap_or(speed).max(speed), direction:number(grid,"windDirection",now).unwrap_or(0.0), rain,snow,storm,stamp:now,until})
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
        w
    }
    pub fn sun(&self, now: DateTime<Utc>) -> glam::Vec3 { solar(now,self.place.lat,self.place.lon) }
    fn summary(&self) -> String {
        let kind=if self.snow>0.0 {"Snow"} else if self.storm {"Thunderstorms"} else if self.rain>0.0 {"Rain"} else {"No precipitation"};
        format!("{kind} · {:.0} °F / {:.1} °C · wind {:.0} mph · clouds {:.0}% · NWS forecast at {} UTC",
            self.temp*1.8+32.0,self.temp,self.speed*2.237,self.cover*100.0,
            DateTime::<Utc>::from_timestamp(self.stamp,0).unwrap_or_default().format("%H:%M"))
    }
}

// NOAA fractional-year solar approximation, east/north/up in the local world.
// Apparent horizon includes the Sun's radius and normal atmospheric refraction.
fn solar(now: DateTime<Utc>, lat: f64, lon: f64) -> glam::Vec3 {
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

async fn get(c:&Client,url:&str) -> Result<Value,String> {
    let mut res=c.get(url).send().await.map_err(|_|"Weather service unavailable")?.error_for_status().map_err(|e| {
        if e.status()==Some(reqwest::StatusCode::NOT_FOUND) {"No weather coverage for this ZIP"} else {"Weather service unavailable"}
    })?;
    let mut bytes=Vec::new();
    while let Some(part)=res.chunk().await.map_err(|_|"Incomplete weather report")? {
        if bytes.len()+part.len()>8*1024*1024 {return Err("Weather report too large".into())}
        bytes.extend_from_slice(&part);
    }
    serde_json::from_slice(&bytes).map_err(|_|"Weather service sent an unreadable report".into())
}
async fn fetch(zip:String, cached:Option<Place>) -> Result<Report,String> {
    let c=Client::builder().timeout(Duration::from_secs(18)).redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("TwilightViewer/","Nightly11 (https://www.starlightkawaii.com/twilight-viewer)"))
        .build().map_err(|_|"Could not start weather lookup")?;
    let place=if let Some(p)=cached {p} else {
        let places=get(&c,&format!("https://api.zippopotam.us/us/{zip}")).await?;
        let point=&places["places"][0];
        let coord=|key:&str,max:f64|point[key].as_str()?.parse::<f64>().ok().filter(|x|x.is_finite() && x.abs()<=max);
        let lat=coord("latitude",90.0).ok_or("ZIP location unavailable")?;
        let lon=coord("longitude",180.0).ok_or("ZIP location unavailable")?;
        let points=get(&c,&format!("https://api.weather.gov/points/{lat:.4},{lon:.4}")).await?;
        let grid=points["properties"]["forecastGridData"].as_str().filter(|x|x.starts_with("https://api.weather.gov/gridpoints/")).ok_or("No NWS forecast for this ZIP")?;
        Place {lat,lon,grid:grid.into()}
    };
    let grid=get(&c,&place.grid).await?;
    Report::from_grid(place,&grid["properties"],Utc::now().timestamp())
}

#[derive(Default)]
pub struct Personal {
    zip:String, pending:Option<Receiver<Result<Report,String>>>, next:Option<Instant>,
    pub report:Option<Report>, pub status:String, last_tick:Option<Instant>,
    pub snow_mm:f32, pub water_mm:f32,
}
impl Personal {
    pub fn poll(&mut self, zip:&str, rt:&Handle, now:Instant) {
        if self.zip!=zip { *self=Self {zip:zip.into(),..Self::default()}; }
        if !valid_zip(zip) {return}
        if let Some(rx)=&self.pending {
            let reply=match rx.try_recv() { Ok(r)=>Some(r), Err(TryRecvError::Empty)=>None, Err(TryRecvError::Disconnected)=>Some(Err("Weather lookup interrupted".into())) };
            if let Some(r)=reply {
                self.pending=None;
                let seconds=match r { Ok(report)=>{self.status=report.summary(); let ttl=(report.until-Utc::now().timestamp()).clamp(60,600);self.report=Some(report);ttl as u64},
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
            let zip=zip.to_owned();let place=self.report.as_ref().map(|r|r.place.clone());
            rt.spawn(async move {let _=tx.send(fetch(zip,place).await);});
        }
        self.advance(now);
    }
    pub fn advance(&mut self, now:Instant) {
        let hours=self.last_tick.replace(now).map_or(0.0,|t|now.saturating_duration_since(t).as_secs_f32().min(900.0)/3600.0);
        if let Some(r)=&self.report {
            let melt=(r.temp.max(0.0)*1.2*hours).min(self.snow_mm);
            self.snow_mm=(self.snow_mm+r.snow*12.0*hours-melt).clamp(0.0,250.0);
            let dry=if r.temp>0.0 {(0.12+0.055*r.temp+0.04*r.speed)*(1.05-r.humidity/100.0)*(1.4-0.6*r.cover)} else {0.0};
            self.water_mm=(self.water_mm+(r.rain*8.0-dry)*hours+melt/10.0).clamp(0.0,6.0);
        }
    }
    pub fn demo(&mut self, snow:bool) {
        if self.report.is_some(){return}
        let r=Report {place:Place {lat:44.66,lon:-111.1,grid:String::new()},cover:if snow {0.86} else {0.72},temp:if snow {-4.0} else {8.0},humidity:84.0,speed:4.6,gust:7.5,direction:248.0,rain:if snow {0.0}else{0.65},snow:if snow {0.78}else{0.0},storm:false,stamp:Utc::now().timestamp(),until:i64::MAX};
        self.status=format!("Offline sample · {}",r.summary());self.snow_mm=if snow {84.0}else{0.0};self.water_mm=if snow {0.0}else{3.5};self.report=Some(r);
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
    let place=Place{lat:45.5,lon:-122.6,grid:String::new()};
    let mut r=Report::from_grid(place.clone(),&g,t).map_err(anyhow::Error::msg)?;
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
    ensure!(frozen.draw(&settings).snow()>0.8);
    let time=Instant::now();let mut run=Personal {report:Some(frozen),last_tick:Some(time),..Default::default()};
    run.advance(time+Duration::from_secs(900)); ensure!(run.snow_mm>0.0 && run.water_mm==0.0);
    run.snow_mm=0.5;let before=run.snow_mm;r.rain=0.0;r.snow=0.0;r.temp=20.0;run.water_mm=5.0;run.report=Some(r);
    run.advance(time+Duration::from_secs(1800));ensure!(run.snow_mm<before && run.water_mm<5.0);
    let stamp=|s|DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc);
    ensure!(solar(stamp("2026-06-21T12:10:00Z"),45.5,-122.6).z<0.0);
    ensure!(solar(stamp("2026-06-21T12:35:00Z"),45.5,-122.6).z>0.0);
    ensure!(solar(stamp("2026-06-22T03:50:00Z"),45.5,-122.6).z>0.0);
    ensure!(solar(stamp("2026-06-22T04:20:00Z"),45.5,-122.6).z<0.0);
    ensure!(!settings.quiet().enabled && settings.quiet().fall()==0.0);
    println!("Nightly 11 personal weather checks passed");
    Ok(())
}
