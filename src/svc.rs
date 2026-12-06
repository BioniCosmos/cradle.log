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
        let time = params.time.timestamp().to_sqlx();
        let tz = params
            .time
            .time_zone()
            .iana_name()
            .context("invalid time format")?;

        let mut tx = ctx.db.begin().await?;

        repo::misc::create(
            tx.as_mut(),
            MiscIn {
                mood: params.mood,
                behaviours: params.behaviors,
                notes: params.notes,
                time,
                tz,
            },
        )
        .await?;
        if params.sleep_hours.is_some() || params.sleep_quality.is_some() {
            repo::sleep::create(
                tx.as_mut(),
                SleepIn {
                    sleep_hours: params.sleep_hours,
                    sleep_quality: params.sleep_quality,
                    source: Default::default(),
                    time,
                    tz,
                },
            )
            .await?;
        }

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
}
