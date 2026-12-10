//! Optional, device-local weather from a weather station's HTTPS observation feed.
use super::{Precipitation, WeatherSettings};
use reqwest::{Client, Url};
use serde::Deserialize;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;

#[derive(Clone, Deserialize, Debug, PartialEq)]
pub struct Observation {
    pub version: u32,
    pub region: String,
    #[serde(default)]
    pub active: u8,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub weather: String,
    #[serde(default)]
    pub amount: u8,
    #[serde(default)]
    pub wind: u8,
    #[serde(default)]
    pub direction: u8,
    #[serde(default)]
    pub size: u8,
    #[serde(default)]
    pub lightning: u8,
    #[serde(default)]
    pub cloud_cover: Option<u8>,
    #[serde(default)]
    pub cloud_ground: Option<f32>,
    #[serde(default)] pub portable: u8,
    #[serde(default)] pub precip_pct: Option<u8>,
    #[serde(default)] pub flake_pct: Option<i16>,
    #[serde(default)] pub depth_mm: Option<i32>,
    #[serde(default)] pub depth_measured: u8,
    #[serde(default)] pub temperature_c: Option<f32>,
    #[serde(default)] pub surface_time: Option<i64>,
    #[serde(default)] pub snow_rate: Option<f32>,
    #[serde(default)] pub water_mm: Option<f32>,
    #[serde(default)] pub water_rate: Option<f32>,
}

pub(crate) fn station_url(text: &str) -> Option<Url> {
    let mut u = Url::parse(text.trim()).ok()?;
    let host = u.host_str()?;
    if u.scheme() != "https"
        || u.port() != Some(12043)
        || u.query().is_some()
        || u.fragment().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
        || ![".secondlife.io", ".lindenlab.com", ".secondlife.com"]
            .iter()
            .any(|s| host.ends_with(s))
    {
        return None;
    }
    let path = u.path().trim_end_matches('/').strip_prefix("/cap/")?;
    if uuid::Uuid::parse_str(path).ok()?.is_nil() || path.len() != 36 {
        return None;
    }
    let base = format!("/cap/{path}/");
    u.set_path(&base);
    Some(u)
}

impl Observation {
    /// World-space base and top in metres, and the share of the sky covered.
    /// Older stations send only the weather name. The terrain beneath the
    /// camera is used as the datum only when the station has supplied none.
    pub fn cloud_layer(&self, terrain: f32) -> [f32; 3] {
        let cover = match self.cloud_cover {
            Some(0) => 0.0,
            Some(1) => 0.25,
            Some(2) => 0.50,
            Some(3) => 0.78,
            Some(4) => 0.98,
            _ => match self.weather.as_str() {
                "cloud" => 0.68,
                "rain" | "snow" | "sleet" => 0.82,
                "storm" | "hail" | "lightning" => 0.98,
                _ => 0.0,
            },
        };
        let ground = self.cloud_ground.filter(|z| z.is_finite() && (-100.0..=4096.0).contains(z)).unwrap_or(terrain);
        let bottom = ground.max(0.0) + 400.0;
        [bottom, bottom + 95.0 + cover * 110.0, cover]
    }

    pub fn ground_depth(&self) -> Option<f32> {
        self.depth_mm.filter(|d| (0..=25400).contains(d)).map(|d| d as f32 / 10.0)
    }

    pub fn surface_at(&self, now: i64) -> (Option<f32>, Option<f32>) {
        let hours=self.surface_time.map_or(0.0,|t| now.saturating_sub(t).clamp(0,7200) as f32 / 3600.0);
        let rate=self.snow_rate.unwrap_or(0.0).clamp(-200.0,100.0);
        let snow=self.ground_depth().map(|cm| (cm+rate*hours/10.0).max(0.0));
        let melt=self.ground_depth().map_or(0.0,|cm| (cm-snow.unwrap_or(cm)).max(0.0));
        let water=self.water_mm.filter(|x| (0.0..=6.0).contains(x))
            .map(|mm| (mm+self.water_rate.unwrap_or(0.0).clamp(-5.0,20.0)*hours+melt).clamp(0.0,6.0));
        (snow,water)
    }
    pub fn surface_now(&self) -> (Option<f32>, Option<f32>) {
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        self.surface_at(now)
    }
    fn weather_path(&self, region: &str, travel: bool, xy: (u8,u8)) -> Result<String, &'static str> {
        if travel && self.portable == 1 {
            return Ok("weather/current".to_owned());
        }
        if self.region != region {
            return Err(if travel { "Linked · update the station for travel weather" }
                       else { "Linked · outside the station region" });
        }
        Ok(format!("weather/{}/{}", xy.0, xy.1))
    }

    fn valid(&self, region: &str) -> bool {
        self.version == 1
            && self.region == region
            && self.active == 1
            && self.amount <= 3
            && self.wind <= 4
            && self.direction <= 7
            && self.size <= 2
            && self.lightning <= 1
            && uuid::Uuid::parse_str(&self.revision).is_ok()
            && matches!(
                self.weather.as_str(),
                "clear"
                    | "cloud"
                    | "wind"
                    | "rain"
                    | "snow"
                    | "hail"
                    | "sleet"
                    | "storm"
                    | "lightning"
            )
    }

    /// Derive the local draw settings. The resident's stored weather stays intact.
    pub fn apply(&self, manual: &WeatherSettings) -> WeatherSettings {
        let mut w = manual.clone();
        w.station_now = None;
        let kind = self.weather.as_str();
        w.enabled = true;
        w.touched = true;
        w.precipitation_on = matches!(
            kind,
            "rain" | "hail" | "sleet" | "snow" | "storm" | "lightning"
        );
        w.precipitation = if matches!(kind, "snow" | "sleet") {
            Precipitation::Snow
        } else {
            Precipitation::Rain
        };
        w.amount = [0.20, 0.42, 0.70, 1.0][usize::from(self.amount.min(3))];
        if matches!(kind, "storm" | "lightning") {
            w.amount = w.amount.max(0.8);
        }
        if let Some(pct) = self.precip_pct.filter(|n| *n <= 100) {
            w.amount = if w.precipitation_on { f32::from(pct) / 100.0 } else { 0.0 };
        }
        w.snow_size = [0.25, 0.5, 0.85][usize::from(self.size.min(2))];
        if let Some(pct) = self.flake_pct.filter(|n| (0..=100).contains(n)) {
            w.snow_size = f32::from(pct) / 100.0;
        }
        w.thunder = manual.station_bolts
            && self.lightning != 0
            && matches!(kind, "rain" | "storm" | "lightning");
        w.wind_on = self.wind > 0 || kind == "wind";
        w.wind_min = [0., 0.10, 0.28, 0.48, 0.66][usize::from(self.wind.min(4))];
        w.wind_max = (w.wind_min + 0.22).min(1.);
        w.wind_follow_region = self.wind == 4;
        w.wind_from = (180.0 + f32::from(self.direction) * 45.0) % 360.0;
        w.in_effect()
    }
}

async fn read(client: &Client, url: Url) -> Result<Observation, &'static str> {
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| "Station did not answer")?
        .error_for_status()
        .map_err(|_| "Station link expired or unavailable")?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Incomplete weather report")?
    {
        if bytes.len() + chunk.len() > 4096 {
            return Err("Station report too large");
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| "Invalid station weather report")
}
/// Only a press on Apply commits the edited link. Pasting never starts a request.
pub fn apply_link(w: &mut WeatherSettings, draft: &str) -> bool {
    let Some(url) = station_url(draft) else {
        return false;
    };
    w.station_link = url.to_string();
    w.station_follow = true;
    w.station_attempt = w.station_attempt.wrapping_add(1);
    w.station_status = "Checking station link…".into();
    true
}
enum Poll {
    Active(Observation),
    Idle(&'static str),
}
type Reply = Result<Poll, &'static str>;
#[derive(Default)]
pub struct Follow {
    link: String,
    attempt: u32,
    idle: Option<&'static str>,
    ack_failed: bool,
    region: String,
    travel: bool,
    next: Option<Instant>,
    received: Option<Instant>,
    notice: Option<&'static str>,
    next_ack: Option<Instant>,
    observation: Option<Observation>,
    pending: Option<Receiver<Reply>>,
    client: Option<Client>,
    confirmed: String,
    ack: Option<(String, Receiver<bool>)>,
}
impl Follow {
    pub fn update(
        &mut self,
        w: &WeatherSettings,
        region: &str,
        xy: (u8, u8),
        rt: &Handle,
        now: Instant,
    ) -> (Option<WeatherSettings>, String) {
        if !w.station_follow || region.is_empty() {
            if !self.link.is_empty() && (!w.station_follow || !w.station_travel) {
                *self = Self::default();
            }
            return (
                None,
                if w.station_follow {
                    "Waiting to enter a region"
                } else {
                    "Disconnected"
                }
                .into(),
            );
        }
        if self.link != w.station_link || self.travel != w.station_travel
            || (!w.station_travel && self.region != region) || self.attempt != w.station_attempt
        {
            *self = Self {
                link: w.station_link.clone(),
                attempt: w.station_attempt,
                region: region.to_owned(),
                travel: w.station_travel,
                ..Default::default()
            };
        }
        let Some(url) = station_url(&self.link) else {
            return (None, "Paste the station HTTPS link to connect.".into());
        };
        if self.client.is_none() {
            self.client = Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(6))
                .build()
                .ok();
        }
        let Some(client) = self.client.clone() else {
            return (None, "HTTPS is unavailable.".into());
        };
        if let Some((revision, rx)) = &self.ack {
            match rx.try_recv() {
                Ok(ok) => {
                    self.ack_failed = !ok;
                    if ok {
                        self.confirmed = revision.clone();
                    }
                    self.ack = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.ack = None;
                    self.ack_failed = true;
                }
                _ => {}
            }
        }

        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok(value) => {
                            self.notice = None;
                            match value {
                                Poll::Active(obs) => {
                                    if self.observation.as_ref().map(|o| &o.revision)
                                        != Some(&obs.revision)
                                    {
                                        self.ack_failed = false;
                                    }
                                    self.observation = Some(obs);
                                    self.idle = None;
                                }
                                Poll::Idle(reason) => {
                                    self.observation = None;
                                    self.idle = Some(reason);
                                }
                            }
                            self.received = Some(now);
                        }
                        Err(reason) => {
                            self.notice = Some(reason);
                            self.observation = None;
                            self.received = None;
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.received = None;
                    self.observation = None;
                    self.notice = Some("Station connection closed");
                }
                _ => {}
            }
        }
        if self.pending.is_none() && self.next.is_none_or(|n| now >= n) {
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            self.next = Some(now + Duration::from_secs(4));
            let region = region.to_owned();
            let travel = w.station_travel;
            rt.spawn(async move {
                let result = async {
                    let info = read(&client, url.clone()).await?;
                    if info.version != 1 || info.region.is_empty() {
                        return Err("Unknown station format");
                    }
                    let route = match info.weather_path(&region, travel, xy) {
                        Ok(route) => route,
                        Err(reason) => return Ok(Poll::Idle(reason)),
                    };
                    let path = url.join(&route).map_err(|_| "Invalid station link")?;
                    let obs = read(&client, path).await?;
                    if obs.version != 1 || obs.region != info.region {
                        return Err("Invalid station weather report");
                    }
                    if obs.active == 0 {
                        return Ok(Poll::Idle(match obs.reason.as_str() {
                            "public" => "Linked · station is in Public mode",
                            "stopped" => "Linked · station is stopped",
                            "outside" => "Linked · outside the station area",
                            _ => "Linked · no local weather here",
                        }));
                    }
                    if !obs.valid(&info.region) {
                        return Err("Invalid weather settings");
                    }
                    Ok(Poll::Active(obs))
                }
                .await;
                let _ = tx.send(result);
            });
        }
        if self
            .received
            .is_some_and(|ts| now.duration_since(ts) < Duration::from_secs(15))
        {
            if let Some(o) = &self.observation {
                return (
                    Some(o.apply(w)),
                    if self.confirmed == o.revision {
                        format!("Linked · {} applied and confirmed", o.weather)
                    } else if self.ack_failed {
                        format!(
                            "Linked · {} applied locally, retrying confirmation",
                            o.weather
                        )
                    } else {
                        format!("Linked · confirming {}", o.weather)
                    },
                );
            }
            return (
                None,
                self.idle.unwrap_or("Linked · no local weather here").into(),
            );
        }
        (None, self.notice.unwrap_or("Checking station link…").into())
    }

    pub fn current(&self) -> Option<&Observation> {
        self.observation.as_ref()
    }

    /// Called after assigning the weather for this frame, and only when environment changes are allowed.
    pub fn applied(&mut self, rt: &Handle) {
        let (Some(obs), Some(client)) = (&self.observation, self.client.clone()) else {
            return;
        };
        let now = Instant::now();
        if self.ack.is_some()
            || self.confirmed == obs.revision
            || self.next_ack.is_some_and(|t| now < t)
        {
            return;
        }
        self.next_ack = Some(now + Duration::from_secs(4));
        let Some(target) = station_url(&self.link).and_then(|u| u.join("applied").ok()) else {
            return;
        };
        let revision = obs.revision.clone();
        let (tx, rx) = mpsc::channel();
        self.ack = Some((revision.clone(), rx));
        rt.spawn(async move {
            let ok = client
                .post(target)
                .body(revision)
                .send()
                .await
                .is_ok_and(|r| r.status().is_success());
            let _ = tx.send(ok);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CAP: &str =
        "https://simhost.agni.secondlife.io:12043/cap/00000000-0000-0000-0000-000000000001";
    fn snow() -> Observation {
        Observation {
            version: 1,
            region: "Richmond".into(),
            active: 1,
            reason: String::new(),
            revision: "00000000-0000-0000-0000-000000000001".into(),
            weather: "snow".into(),
            amount: 3,
            wind: 2,
            direction: 0,
            size: 1,
            lightning: 1,
            cloud_cover: None,
            cloud_ground: None, portable: 1, precip_pct: None, flake_pct: None, depth_mm: None, depth_measured: 0, temperature_c: None, surface_time: None, snow_rate: None, water_mm: None, water_rate: None,
        }
    }
    #[test]
    fn station_cloud_base_is_anchored_to_terrain() {
        let mut obs = snow();
        obs.cloud_ground = Some(37.0);
        obs.cloud_cover = Some(4);
        for local_terrain in [10.0, 100.0, 400.0, 950.0] {
            let [base, top, cover] = obs.cloud_layer(local_terrain);
            assert_eq!(base, 437.0);
            assert!(top > base && cover > 0.9);
        }
        obs.cloud_cover = Some(0);
        assert_eq!(obs.cloud_layer(0.0)[2], 0.0);
        assert_eq!(snow().cloud_layer(30.0)[0], 430.0);
    }
    #[test]
    fn travel_routes_and_zip_effects() {
        let mut obs = snow();
        assert!(obs.weather_path("Elsewhere",false,(34,56)).is_err());
        assert_eq!(obs.weather_path("Elsewhere",true,(34,56)).unwrap(),"weather/current");
        obs.portable = 0;
        assert!(obs.weather_path("Elsewhere",true,(34,56)).is_err());
        assert_eq!(obs.weather_path("Richmond",false,(34,56)).unwrap(),"weather/34/56");
        obs.precip_pct = Some(16); obs.flake_pct = Some(71); obs.depth_mm = Some(76);
        let manual = WeatherSettings::default();
        assert_eq!(obs.apply(&manual).snow_size,0.71);
        assert_eq!(obs.ground_depth(),Some(7.6));
        obs.weather = "storm".into();
        assert_eq!(obs.apply(&manual).amount,0.16);
        obs.depth_mm=Some(-1); assert_eq!(obs.ground_depth(),None);
        assert!(!manual.station_travel);
    }
    #[test]
    fn frozen_warm_and_drying_surface() {
        let mut o=snow();o.surface_time=Some(1000);o.depth_mm=Some(100);o.snow_rate=Some(0.0);
        o.water_mm=Some(2.0);o.water_rate=Some(0.0);
        assert_eq!(o.surface_at(4600),(Some(10.0),Some(2.0)));
        o.snow_rate=Some(-10.0);o.water_rate=Some(-0.5);
        assert_eq!(o.surface_at(4600),(Some(9.0),Some(2.5)));
        o.depth_mm=Some(0);assert_eq!(o.surface_at(4600),(Some(0.0),Some(1.5)));
    }
    #[test]
    fn requires_a_simulator_capability() {
        let u = station_url(CAP).unwrap();
        assert_eq!(
            u.join("weather/55/60").unwrap().path(),
            "/cap/00000000-0000-0000-0000-000000000001/weather/55/60"
        );
        for bad in [
            CAP.replace("https:", "http:"),
            CAP.replace(".secondlife.io", ".secondlife.io.example.com"),
            format!("{CAP}?x"),
            CAP.replace("/cap/", "/other/"),
        ] {
            assert!(station_url(&bad).is_none());
        }
    }
    #[test]
    fn snow_matches_the_station_and_preserves_ground_preferences() {
        let s = snow();
        assert!(s.valid("Richmond"));
        assert!(!s.valid("Elsewhere"));
        let manual = WeatherSettings {
            snow_settles: true,
            puddles: false,
            aurora: true,
            ..Default::default()
        };
        let draw = s.apply(&manual);
        assert!(draw.snowing() && draw.snow_settles && draw.aurora);
        assert!(!manual.enabled && !draw.thunder && !draw.puddles);
        assert_eq!(draw.wind_from, 180.0);
        assert_eq!(draw.amount, 1.0);
    }
    #[test]
    fn storm_respects_the_lightning_switch() {
        let mut s = snow();
        s.weather = "storm".into();
        s.amount = 0;
        let mut w = WeatherSettings::default();
        assert!(s.apply(&w).thunder);
        w.station_bolts = false;
        let rain = s.apply(&w);
        assert!(!rain.thunder && !rain.snowing() && rain.amount >= 0.8);
        s.active = 0;
        assert!(!s.valid("Richmond"));
    }

    #[test]
    fn apply_commits_only_valid_links_and_can_retry() {
        let mut w = WeatherSettings::default();
        assert!(!apply_link(&mut w, "unfinished"));
        assert!(!w.station_follow && w.station_link.is_empty());
        assert!(apply_link(&mut w, CAP));
        let committed = w.station_link.clone();
        let attempt = w.station_attempt;
        assert!(!apply_link(&mut w, "https://example.org"));
        assert!(w.station_follow && w.station_link == committed && w.station_attempt == attempt);
        assert!(apply_link(&mut w, CAP));
        assert_ne!(w.station_attempt, attempt);
    }
    #[test]
    fn confirmed_requires_the_station_ack_for_this_revision() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let mut w = WeatherSettings::default();
        apply_link(&mut w, CAP);
        let now = Instant::now();
        let mut f = Follow {
            link: w.station_link.clone(),
            region: "Richmond".into(),
            attempt: w.station_attempt,
            next: Some(now + Duration::from_secs(60)),
            ..Default::default()
        };
        let (tx, rx) = mpsc::channel();
        f.pending = Some(rx);
        tx.send(Ok(Poll::Active(snow())))
            .unwrap_or_else(|_| panic!());
        let (_, reading) = f.update(&w, "Richmond", (1, 1), rt.handle(), now);
        assert!(reading.contains("confirming") && !reading.contains("applied and confirmed"));
        let (tx, rx) = mpsc::channel();
        f.ack = Some((snow().revision, rx));
        tx.send(false).unwrap();
        assert!(
            f.update(&w, "Richmond", (1, 1), rt.handle(), now)
                .1
                .contains("retrying")
        );
        let (tx, rx) = mpsc::channel();
        f.ack = Some((snow().revision, rx));
        tx.send(true).unwrap();
        assert!(
            f.update(&w, "Richmond", (1, 1), rt.handle(), now)
                .1
                .contains("applied and confirmed")
        );
        let (tx, rx) = mpsc::channel();
        f.pending = Some(rx);
        tx.send(Ok(Poll::Idle("Linked · station is stopped")))
            .unwrap_or_else(|_| panic!());
        let (weather, status) = f.update(&w, "Richmond", (1, 1), rt.handle(), now);
        assert!(weather.is_none());
        assert!(status.contains("stopped"));
    }
}
