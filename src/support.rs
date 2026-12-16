//! Helpers shared by the package's modules.

use std::future::Future;
use std::pin::Pin;

use laravel::db::{self, Builder, Values, col};
use laravel::model::{Model, ModelList as _};

use crate::error::{Kind, NotFound};
use crate::names::unique;

/// Work to run in a transaction.
pub(crate) type Work<'a> = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + 'a>>;

/// Runs `work` in a transaction on the default connection. Boxing the work keeps this function
/// free of the callers' model types, as the framework's own `create` does.
pub(crate) async fn atomically(work: Work<'_>) -> laravel::Result<()> {
    db::transaction(async move |_| work.await).await
}

/// The polymorphic reference to a model that holds roles or permissions: its morph name and key.
#[derive(Debug, Clone)]
pub(crate) struct Subject<K> {
    pub(crate) morph: &'static str,
    pub(crate) key: K,
}

/// Returns the reference to `model`.
pub(crate) fn subject<M: Model>(model: &M) -> laravel::Result<Subject<M::Key>> {
    let key = std::slice::from_ref(model)
        .keys()
        .into_iter()
        .next()
        .ok_or_else(|| laravel::Error::msg("a model has no key"))?;

    Ok(Subject {
        morph: M::META.morph,
        key,
    })
}

impl<K: laravel::model::ModelKey> Subject<K> {
    /// Returns a query of `table`'s rows that belong to the model, with `table`'s columns
    /// qualified so the query may join other tables.
    pub(crate) fn rows(&self, table: &'static str) -> Builder {
        db::table(table)
            .filter(col(format!("{table}.model_type")).eq(self.morph))
            .filter(col(format!("{table}.model_id")).eq(self.key.clone()))
    }

    /// Inserts a row of `table` for each of `ids`, keeping rows that already exist.
    pub(crate) async fn attach(&self, table: &'static str, column: &'static str, ids: &[i64]) -> laravel::Result<()> {
        if ids.is_empty() {
            return Ok(());
        }

        let rows: Vec<Values> = ids
            .iter()
            .map(|id| {
                Values::new()
                    .set(column, *id)
                    .set("model_type", self.morph)
                    .set("model_id", self.key.clone())
            })
            .collect();
        db::table(table).insert_or_ignore(rows).await?;

        Ok(())
    }
}

/// Returns a query that selects the `id` of each row of `kind`'s table named in `names`.
pub(crate) fn ids_named(kind: Kind, names: &[String]) -> Builder {
    db::table(kind.table()).select(["id"]).filter(col("name").is_in(names))
}

/// Returns the keys of the `kind` rows named `names`, or a [`NotFound`] error that lists the
/// names that don't exist.
pub(crate) async fn ids_of(kind: Kind, names: Vec<String>) -> laravel::Result<Vec<i64>> {
    let names = unique(names);
    if names.is_empty() {
        return Ok(Vec::new());
    }

    let found: Vec<(i64, String)> = db::table(kind.table())
        .select(["id", "name"])
        .filter(col("name").is_in(&names))
        .get()
        .await?;

    let missing: Vec<String> = names
        .into_iter()
        .filter(|name| !found.iter().any(|(_, found)| found == name))
        .collect();
    if !missing.is_empty() {
        return Err(NotFound::new(kind, missing).into());
    }

    Ok(found.into_iter().map(|(id, _)| id).collect())
}
