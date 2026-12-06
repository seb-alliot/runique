# Exemple

```rust
use runique_cli::migration::snapshot_file_path;
assert_eq!(snapshot_file_path("migrations", "users"), "migrations/snapshots/tables/users.rs");
```
