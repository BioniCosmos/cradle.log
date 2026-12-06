use anyhow::{Error, Result};
use sqlx::{PgExecutor, query, query_as};

use crate::types::{LogRow, MiscIn, SleepIn};

pub mod misc {
    use super::*;

    pub async fn create(db: impl PgExecutor<'_>, x: MiscIn<'_>) -> Result<()> {
        query!(
            "INSERT INTO misc (mood, behaviours, notes, time, tz) VALUES ($1, $2, $3, $4, $5)",
            x.mood,
            &x.behaviours,
            x.notes,
            x.time as _,
            x.tz,
        )
        .execute(db)
        .await?;
        Ok(())
    }
}

pub mod sleep {
    use super::*;

    pub async fn create(db: impl PgExecutor<'_>, x: SleepIn<'_>) -> Result<()> {
        query!(
            "INSERT INTO sleep (sleep_hours, sleep_quality, source, time, tz)
                VALUES ($1, $2, $3, $4, $5)",
            x.sleep_hours,
            x.sleep_quality,
            x.source as _,
            x.time as _,
            x.tz,
        )
        .execute(db)
        .await?;
        Ok(())
    }
}

pub mod log {
    use super::*;

    pub async fn query(db: impl PgExecutor<'_>) -> Result<Vec<LogRow>> {
        query_as!(
            LogRow,
            r#"
            WITH misc AS (
              SELECT
                date,
                json_arrayagg(
                  json_object('time': time, 'tz': tz, 'mood': mood, 'behaviours': behaviours, 'notes': notes)
                  ORDER BY time
                ) records
              FROM misc GROUP BY date
            ), sleep AS (
              SELECT
                date,
                json_arrayagg(
                  json_object('time': time, 'tz': tz, 'hours': sleep_hours, 'quality': sleep_quality)
                  ORDER BY time
                ) records
              FROM sleep GROUP BY date
            )
            SELECT
              COALESCE(misc.date, sleep.date) AS "date!: _",
              COALESCE(misc.records, CAST('[]' AS json)) AS "misc!: _",
              COALESCE(sleep.records, CAST('[]' AS json)) AS "sleep!: _"
            FROM misc FULL JOIN sleep ON misc.date = sleep.date ORDER BY 1;
            "#,
        )
        .fetch_all(db)
        .await
        .map_err(Error::new)
    }
}
