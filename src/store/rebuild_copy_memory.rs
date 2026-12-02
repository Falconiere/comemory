//! The memory-state half of [`super::rebuild_copy`]'s preservation copy: what
//! a markdown replay of `memories` cannot restore — the access history that
//! prune's cold signal reads, and the `memory_vec` vectors (an explicit
//! `--vector` exists nowhere but this database).

use crate::prelude::*;
use crate::store::Connection;
use crate::store::rebuild_copy::{old_column_exists, old_table_exists};

/// Carry `access_count`/`last_accessed` over for every memory the replay
/// re-created, and copy the `memory_vec` rows of the survivors. Runs after
/// the markdown replay, so a memory deleted from disk stays gone.
pub(crate) fn copy_memory_state(conn: &Connection) -> Result<()> {
    if old_table_exists(conn, "memories")? && old_column_exists(conn, "memories", "access_count")? {
        conn.execute_batch(
            "UPDATE main.memories SET \
                 access_count = (SELECT o.access_count FROM old.memories o WHERE o.id = main.memories.id), \
                 last_accessed = (SELECT o.last_accessed FROM old.memories o WHERE o.id = main.memories.id) \
             WHERE id IN (SELECT id FROM old.memories);",
        )?;
    }
    if old_table_exists(conn, "memory_vec")? {
        conn.execute_batch(
            "INSERT OR IGNORE INTO main.memory_vec(memory_id, embedding) \
             SELECT memory_id, embedding FROM old.memory_vec \
              WHERE memory_id IN (SELECT id FROM main.memories);",
        )?;
    }
    Ok(())
}
