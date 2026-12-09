use anyhow::{Error, Result};
use jiff_sqlx::Timestamp;
use sqlx::{PgConnection, PgExecutor, QueryBuilder, query, query_as};
use uuid::Uuid;

use crate::types::{IllnessIn, LogRow, MiscIn, SleepIn};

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
            "INSERT INTO sleep (hours, quality, source, time, tz)
                VALUES ($1, $2, $3, $4, $5)",
            x.hours,
            x.quality,
            x.source as _,
            x.time as _,
            x.tz,
        )
        .execute(db)
        .await?;
        Ok(())
    }
}

pub mod illness {
    use super::*;

    pub async fn create(
        db: &mut PgConnection,
        xs: &[IllnessIn],
        time: Timestamp,
        tz: &str,
    ) -> Result<()> {
        if xs.is_empty() {
            return Ok(());
        }

        let ids: Vec<Uuid> =
            QueryBuilder::new("INSERT INTO episodes (diseases, status, start_time, tz) ")
                .push_values(xs, |mut row, x| {
                    row.push_bind(&x.diseases)
                        .push_bind("active")
                        .push_bind(time)
                        .push_bind(tz);
                })
                .push(" RETURNING id")
                .build_query_scalar()
                .fetch_all(db.as_mut())
                .await?;
        QueryBuilder::new("INSERT INTO condition (symptoms, pain, episode_id, time, tz) ")
            .push_values(xs.iter().zip(&ids), |mut row, (x, id)| {
                row.push_bind(&x.symptoms)
                    .push_bind(x.pain)
                    .push_bind(id)
                    .push_bind(time)
                    .push_bind(tz);
            })
            .build()
            .execute(db.as_mut())
            .await?;
        QueryBuilder::new("INSERT INTO care (medications, treatments, episode_id, time, tz) ")
            .push_values(xs.iter().zip(&ids), |mut row, (x, id)| {
                row.push_bind(&x.medications)
                    .push_bind(&x.treatments)
                    .push_bind(id)
                    .push_bind(time)
                    .push_bind(tz);
            })
            .build()
            .execute(db.as_mut())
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
                  json_object('time': time, 'tz': tz, 'hours': hours, 'quality': quality)
                  ORDER BY time
                ) records
              FROM sleep GROUP BY date
            )
            SELECT
              COALESCE(misc.date, sleep.date) AS "date!: _",
              COALESCE(misc.records, CAST('[]' AS json)) AS "misc!: _",
              COALESCE(sleep.records, CAST('[]' AS json)) AS "sleep!: _"
            FROM misc FULL JOIN sleep ON misc.date = sleep.date ORDER BY 1 DESC
            "#,
        )
        .fetch_all(db)
        .await
        .map_err(Error::new)
    }
}
