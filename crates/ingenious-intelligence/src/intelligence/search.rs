use anyhow::Result;
use sqlx::{Row, SqlitePool};

use ingenious_skills::TranscriptSegment;

// Backing table is named `transcript_segments` to avoid conflicting with FTS5
// shadow tables (which follow the pattern `<vtab_name>_data`, `<vtab_name>_idx`, …).
const TABLE: &str = "transcript_segments";
const FTS: &str = "transcript_fts";

/// Initialise the FTS5 virtual table and its backing content table.
pub async fn create_fts_table(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS transcript_segments (
            id      INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id  TEXT    NOT NULL,
            start   REAL    NOT NULL,
            end_t   REAL    NOT NULL,
            text    TEXT    NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    // FTS5 virtual table backed by transcript_segments.
    sqlx::query(
        "CREATE VIRTUAL TABLE IF NOT EXISTS transcript_fts
         USING fts5(text, content=transcript_segments, content_rowid=id)",
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Index transcript segments for a run.
pub async fn index_segments(
    pool: &SqlitePool,
    run_id: &str,
    segments: &[TranscriptSegment],
) -> Result<()> {
    for seg in segments {
        let rowid: i64 = sqlx::query_scalar(
            "INSERT INTO transcript_segments (run_id, start, end_t, text) VALUES (?,?,?,?) RETURNING id",
        )
        .bind(run_id)
        .bind(seg.start_secs)
        .bind(seg.end_secs)
        .bind(&seg.text)
        .fetch_one(pool)
        .await?;

        sqlx::query("INSERT INTO transcript_fts(rowid, text) VALUES (?,?)")
            .bind(rowid)
            .bind(&seg.text)
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Search segments for a run matching the full-text query.
pub async fn search(
    pool: &SqlitePool,
    run_id: &str,
    query: &str,
    limit: i64,
) -> Result<Vec<TranscriptSegment>> {
    let _ = (TABLE, FTS); // suppress dead_code if unused outside tests
    let rows = sqlx::query(
        "SELECT d.start, d.end_t, d.text
         FROM transcript_fts f
         JOIN transcript_segments d ON f.rowid = d.id
         WHERE f.text MATCH ? AND d.run_id = ?
         LIMIT ?",
    )
    .bind(query)
    .bind(run_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| TranscriptSegment {
            start_secs: r.get(0),
            end_secs: r.get(1),
            text: r.get(2),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn mem_pool() -> SqlitePool {
        SqlitePoolOptions::new()
            .connect("sqlite::memory:")
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn create_tables_is_idempotent() {
        let pool = mem_pool().await;
        create_fts_table(&pool).await.unwrap();
        create_fts_table(&pool).await.unwrap(); // second call must not fail
    }

    #[tokio::test]
    async fn index_and_search_roundtrip() {
        let pool = mem_pool().await;
        create_fts_table(&pool).await.unwrap();

        let segs = vec![
            TranscriptSegment {
                start_secs: 0.0,
                end_secs: 5.0,
                text: "hello world".into(),
            },
            TranscriptSegment {
                start_secs: 5.0,
                end_secs: 10.0,
                text: "rust programming".into(),
            },
        ];
        index_segments(&pool, "run-1", &segs).await.unwrap();

        let results = search(&pool, "run-1", "rust", 10).await.unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].text.contains("rust"));
    }

    #[tokio::test]
    async fn search_across_runs_is_scoped() {
        let pool = mem_pool().await;
        create_fts_table(&pool).await.unwrap();

        let segs = vec![TranscriptSegment {
            start_secs: 0.0,
            end_secs: 5.0,
            text: "hello world".into(),
        }];
        index_segments(&pool, "run-a", &segs).await.unwrap();
        index_segments(&pool, "run-b", &segs).await.unwrap();

        let results = search(&pool, "run-a", "hello", 10).await.unwrap();
        assert_eq!(results.len(), 1);
    }
}
