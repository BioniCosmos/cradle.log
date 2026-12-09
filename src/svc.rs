use anyhow::{Context as _, Result};
use jiff::{ZonedDateTime, tz::TimeZone};
use jiff_sqlx::ToSqlx as _;
use tracing::instrument;

use crate::{
    repo,
    types::{
        Context, Log, LogIn, LogMisc, LogRow, LogRowMisc, LogRowSleep, LogSleep, MiscIn, SleepIn,
    },
};

pub mod log {
    use super::*;

    #[instrument(err, skip(ctx))]
    pub async fn create(ctx: &Context, params: LogIn) -> Result<()> {
        if params.mood.is_none()
            && params.sleep_hours.is_none()
            && params.sleep_quality.is_none()
            && params.behaviours.is_empty()
            && params.illnesses.is_empty()
            && params.notes.trim().is_empty()
        {
            return Err(anyhow::Error::new(Error::Empty));
        }
        if params.illnesses.iter().any(|x| {
            !x.symptoms.is_empty() && x.pain.is_none() || x.pain.is_some() && x.symptoms.is_empty()
        }) {
            return Err(anyhow::Error::new(Error::IncompleteCondition));
        }

        let time = params.time.timestamp().to_sqlx();
        let tz = params
            .time
            .time_zone()
            .iana_name()
            .context("invalid time format")?;
        let mut tx = ctx.db.begin().await?;

        if params.mood.is_some() || !params.behaviours.is_empty() || !params.notes.trim().is_empty()
        {
            repo::misc::create(
                tx.as_mut(),
                MiscIn {
                    mood: params.mood,
                    behaviours: params.behaviours,
                    notes: params.notes,
                    time,
                    tz,
                },
            )
            .await?;
        }
        if let Some(hours) = params.sleep_hours {
            repo::sleep::create(
                tx.as_mut(),
                SleepIn {
                    hours,
                    quality: params.sleep_quality,
                    source: Default::default(),
                    time,
                    tz,
                },
            )
            .await?;
        }
        repo::illness::create(&mut tx, &params.illnesses, time, tz).await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn query(ctx: &Context) -> Result<Vec<Log>> {
        let logs = repo::log::query(&ctx.db)
            .await?
            .into_iter()
            .map(|LogRow { date, misc, sleep }| Log {
                date: date.to_jiff(),
                misc: misc
                    .into_inner()
                    .into_iter()
                    .map(
                        |LogRowMisc {
                             time,
                             tz,
                             mood,
                             behaviours,
                             notes,
                         }| LogMisc {
                            time: ZonedDateTime::new(time.to_jiff(), TimeZone::get(&tz).unwrap()),
                            mood,
                            behaviours,
                            notes,
                        },
                    )
                    .collect(),
                sleep: sleep
                    .into_inner()
                    .into_iter()
                    .map(
                        |LogRowSleep {
                             time,
                             tz,
                             hours,
                             quality,
                         }| LogSleep {
                            time: ZonedDateTime::new(time.to_jiff(), TimeZone::get(&tz).unwrap()),
                            hours,
                            quality,
                        },
                    )
                    .collect(),
            })
            .collect();
        Ok(logs)
    }

    #[derive(Debug)]
    pub enum Error {
        Empty,
        IncompleteCondition,
    }
    impl std::error::Error for Error {}
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            use Error::*;
            match self {
                Empty => write!(f, "empty log"),
                IncompleteCondition => write!(f, "incomplete condition"),
            }
        }
    }
}
