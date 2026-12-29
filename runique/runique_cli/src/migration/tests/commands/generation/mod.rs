//! What `makemigrations` writes, action by action: the `up` of each case, its
//! `down` (the `up` read backwards), the place it has in its file and the
//! place its file has in the run. The files are read through `steps`, which
//! lists the statements of a body in order; what one statement holds is
//! checked on the text itself.
mod altered_table;
mod changed_column;
mod created_columns;
mod cycle_keys;
mod dropped_table;
mod enum_stages;
mod extend_blocks;
mod indexes_and_keys;
mod key_actions;
mod lib_and_file_head;
mod paused_table;
mod primary_key;
mod several_column_foreign_key;
mod several_column_primary_key;
mod statement_steps;
mod table_order;
