use jiff::{ZonedDateTime, civil::Date};
use jiff_sqlx::Timestamp;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Type, types::Json};
use uuid::Uuid;

pub struct Context {
    pub db: PgPool,
}

pub struct MiscIn<'a> {
    pub mood: Option<i16>,
    pub behaviours: Vec<String>,
    pub notes: String,
    pub time: Timestamp,
    pub tz: &'a str,
}

pub struct Misc {
    pub id: Uuid,
    pub mood: Option<i16>,
    pub behaviours: Vec<String>,
    pub notes: String,
    pub time: Timestamp,
    pub tz: String,
    pub date: jiff_sqlx::Date,
}

pub struct SleepIn<'a> {
    pub hours: f32,
    pub quality: Option<i16>,
    pub source: SleepSource,
    pub time: Timestamp,
    pub tz: &'a str,
}

pub struct Sleep {
    pub id: Uuid,
    pub hours: f32,
    pub quality: Option<i16>,
    pub source: SleepSource,
    pub time: Timestamp,
    pub tz: String,
    pub date: jiff_sqlx::Date,
}

#[derive(Default, Type)]
#[sqlx(type_name = "text", rename_all = "kebab-case")]
pub enum SleepSource {
    #[default]
    Manual,
}

pub struct LogRow {
    pub date: jiff_sqlx::Date,
    pub misc: Json<Vec<LogRowMisc>>,
    pub sleep: Json<Vec<LogRowSleep>>,
}

#[derive(Deserialize)]
pub struct LogRowMisc {
    pub time: Timestamp,
    pub tz: String,
    pub mood: Option<i16>,
    pub behaviours: Vec<String>,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct LogRowSleep {
    pub time: Timestamp,
    pub tz: String,
    pub hours: f32,
    pub quality: Option<i16>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogIn {
    pub time: ZonedDateTime,
    pub mood: Option<i16>,
    pub sleep_hours: Option<f32>,
    pub sleep_quality: Option<i16>,
    pub behaviours: Vec<String>,
    pub illnesses: Vec<IllnessIn>,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
pub struct IllnessIn {
    pub diseases: Vec<String>,
    pub symptoms: Vec<String>,
    pub medications: Vec<String>,
    pub treatments: Vec<String>,
    pub pain: Option<i16>,
}

#[derive(Serialize)]
pub struct Log {
    pub date: Date,
    pub misc: Vec<LogMisc>,
    pub sleep: Vec<LogSleep>,
}

#[derive(Serialize)]
pub struct LogMisc {
    pub time: ZonedDateTime,
    pub mood: Option<i16>,
    pub behaviours: Vec<String>,
    pub notes: String,
}

#[derive(Serialize)]
pub struct LogSleep {
    pub time: ZonedDateTime,
    pub hours: f32,
    pub quality: Option<i16>,
}
