//! An account's screens. A document is stored as the JSON of the model's
//! `ScreenDocument`; the management API converts it, and the renderer reads it.
//! A mashup's document names the screens its views show, and deleting a screen
//! empties those views.

use std::sync::Arc;

use serde_json::Value;
use sqlx::{SqliteConnection, SqlitePool};

use crate::clock::Clock;

/// Names a screen's templates read besides its data sources, which no data source
/// may take: the time of the render, the device, the deployment's secrets, and in
/// an `each` the element and the count left out.
pub const TEMPLATE_NAMES: [&str; 5] = ["now", "device", "secrets", "item", "hidden"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub id: i64,
    pub name: String,
    /// JSON in the shape of the model's `ScreenDocument`.
    pub document: String,
    pub updated_at: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("screen storage: {0}")]
    Storage(#[from] sqlx::Error),
    /// A mashup's view shows what it cannot, or the screen is shown in another
    /// mashup's view and cannot become one.
    #[error("{0}")]
    Refused(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub id: i64,
    pub name: String,
    /// A mashup's views, as the JSON its document holds; `None` for a screen
    /// that is not a mashup.
    pub views: Option<String>,
    pub updated_at: i64,
}

pub struct Screens {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
}

impl Screens {
    #[must_use]
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Self {
        Self { pool, clock }
    }

    /// The account's screens without their documents.
    ///
    /// # Errors
    ///
    /// When storage fails.
    pub async fn list(&self, account_id: i64) -> Result<Vec<Summary>, sqlx::Error> {
        sqlx::query_as!(
            Summary,
            r#"SELECT id, name, json_extract(document, '$.mashup.views') AS "views?: String", updated_at
             FROM screens WHERE account_id = ? ORDER BY name, id"#,
            account_id
        )
        .fetch_all(&self.pool)
        .await
    }

    /// # Errors
    ///
    /// `Refused` for a mashup whose views [`Screens::refusal`] refuses;
    /// otherwise when storage fails.
    pub async fn create(
        &self,
        account_id: i64,
        name: &str,
        document: &str,
    ) -> Result<Screen, Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        if let Some(reason) = refusal(&mut tx, account_id, None, document).await? {
            return Err(Error::Refused(reason));
        }
        let now = self.clock.now();
        let screen = sqlx::query_as!(
            Screen,
            "INSERT INTO screens (account_id, name, document, updated_at) VALUES (?, ?, ?, ?)
             RETURNING id AS \"id!\", name, document, updated_at",
            account_id,
            name,
            document,
            now
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(screen)
    }

    /// Why `document` cannot be saved, for the screen `this` when it replaces
    /// one, as `create` and `update` check it: a mashup's view shows the mashup
    /// itself, a screen the account does not have, or a mashup; or `this` is
    /// shown in another mashup's view, so it cannot become a mashup. `None`
    /// when nothing stands in the way.
    ///
    /// # Errors
    ///
    /// When storage fails.
    pub async fn refusal(
        &self,
        account_id: i64,
        this: Option<i64>,
        document: &str,
    ) -> Result<Option<String>, sqlx::Error> {
        let mut connection = self.pool.acquire().await?;
        refusal(&mut connection, account_id, this, document).await
    }

    /// The account's screen; `None` when it has no such screen.
    ///
    /// # Errors
    ///
    /// When storage fails.
    pub async fn get(&self, account_id: i64, id: i64) -> Result<Option<Screen>, sqlx::Error> {
        sqlx::query_as!(
            Screen,
            "SELECT id, name, document, updated_at FROM screens WHERE id = ? AND account_id = ?",
            id,
            account_id
        )
        .fetch_optional(&self.pool)
        .await
    }

    /// # Errors
    ///
    /// `Refused` for a document [`Screens::refusal`] refuses; otherwise when
    /// storage fails.
    pub async fn update(
        &self,
        account_id: i64,
        id: i64,
        name: &str,
        document: &str,
    ) -> Result<Option<Screen>, Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let found = sqlx::query_scalar!(
            "SELECT id FROM screens WHERE id = ? AND account_id = ?",
            id,
            account_id
        )
        .fetch_optional(&mut *tx)
        .await?;
        if found.is_none() {
            return Ok(None);
        }
        if let Some(reason) = refusal(&mut tx, account_id, Some(id), document).await? {
            return Err(Error::Refused(reason));
        }
        let now = self.clock.now();
        let screen = sqlx::query_as!(
            Screen,
            "UPDATE screens SET name = ?, document = ?, updated_at = ?
             WHERE id = ? AND account_id = ?
             RETURNING id, name, document, updated_at",
            name,
            document,
            now,
            id,
            account_id
        )
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(screen)
    }

    /// Deletes the screen, and with it its place in every playlist and in every
    /// mashup's views, which are left empty; a device that slept on it shows the
    /// server's own sleep screen instead, and one pinned on it goes back to its
    /// schedule. `false` when the account has no such screen.
    ///
    /// # Errors
    ///
    /// When storage fails.
    pub async fn delete(&self, account_id: i64, id: i64) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        // A device going through a playlist that loses a screen starts it again
        // at its first.
        sqlx::query!(
            "UPDATE devices SET playlist_position = NULL
             WHERE account_id = ?
               AND position_playlist_id IN (SELECT playlist_id FROM playlist_screens WHERE screen_id = ?)",
            account_id,
            id
        )
        .execute(&mut *tx)
        .await?;
        let deleted = sqlx::query!(
            "DELETE FROM screens WHERE id = ? AND account_id = ?",
            id,
            account_id
        )
        .execute(&mut *tx)
        .await?;
        if deleted.rows_affected() == 1 {
            let mashups = sqlx::query!(
                r#"SELECT id AS "id!", document FROM screens
                   WHERE account_id = ? AND json_extract(document, '$.mashup') IS NOT NULL"#,
                account_id
            )
            .fetch_all(&mut *tx)
            .await?;
            let now = self.clock.now();
            for mashup in mashups {
                let Some(document) = without_screen(&mashup.document, id) else {
                    continue;
                };
                sqlx::query!(
                    "UPDATE screens SET document = ?, updated_at = ? WHERE id = ?",
                    document,
                    now,
                    mashup.id
                )
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;
        Ok(deleted.rows_affected() == 1)
    }
}

/// What [`Screens::refusal`] answers, read on `connection`, so a write can check
/// inside its own transaction.
async fn refusal(
    connection: &mut SqliteConnection,
    account_id: i64,
    this: Option<i64>,
    document: &str,
) -> Result<Option<String>, sqlx::Error> {
    let document: Value = serde_json::from_str(document).unwrap_or(Value::Null);
    let Some(views) = document.pointer("/mashup/views").and_then(Value::as_array) else {
        return Ok(None);
    };
    for (index, view) in views.iter().enumerate() {
        let Some(id) = view.get("screen").and_then(Value::as_i64) else {
            continue;
        };
        let place = index + 1;
        if Some(id) == this {
            return Ok(Some(format!("View {place} shows the mashup itself.")));
        }
        let shown = sqlx::query!(
            r#"SELECT name, json_extract(document, '$.mashup') IS NOT NULL AS "mashup!: bool"
               FROM screens WHERE id = ? AND account_id = ?"#,
            id,
            account_id
        )
        .fetch_optional(&mut *connection)
        .await?;
        match shown {
            None => {
                return Ok(Some(format!(
                    "View {place} shows screen {id}, which does not exist."
                )));
            }
            Some(shown) if shown.mashup => {
                return Ok(Some(format!(
                    "View {place} shows {}, a mashup: a view shows a screen that is not one.",
                    shown.name
                )));
            }
            Some(_) => {}
        }
    }
    if let Some(this) = this {
        let showing = sqlx::query_scalar!(
            r#"SELECT screens.name AS "name!" FROM screens, json_each(screens.document, '$.mashup.views') AS view
               WHERE screens.account_id = ? AND json_extract(view.value, '$.screen') = ?
               LIMIT 1"#,
            account_id,
            this
        )
        .fetch_optional(&mut *connection)
        .await?;
        if let Some(name) = showing {
            return Ok(Some(format!(
                "{name} shows this screen in a view, so it cannot become a mashup: a view shows a screen that is not one."
            )));
        }
    }
    Ok(None)
}

/// A mashup's document with every view that shows `screen` left empty; `None`
/// when none shows it.
fn without_screen(document: &str, screen: i64) -> Option<String> {
    let mut document: serde_json::Value = serde_json::from_str(document).ok()?;
    let views = document.pointer_mut("/mashup/views")?.as_array_mut()?;
    let mut emptied = false;
    for view in views
        .iter_mut()
        .filter_map(serde_json::Value::as_object_mut)
    {
        if view.get("screen").and_then(serde_json::Value::as_i64) == Some(screen) {
            view.remove("screen");
            emptied = true;
        }
    }
    emptied.then(|| document.to_string())
}

#[cfg(test)]
mod tests {
    use super::without_screen;

    #[test]
    fn deleting_a_screen_empties_each_view_that_shows_it() {
        let mashup =
            r#"{"mashup":{"layout":"2x2","views":[{"screen":3},{"screen":4},{},{"screen":3}]}}"#;
        assert_eq!(
            without_screen(mashup, 3).as_deref(),
            Some(r#"{"mashup":{"layout":"2x2","views":[{},{"screen":4},{},{}]}}"#)
        );
        assert_eq!(without_screen(mashup, 5), None);
    }
}
