mod types_migration {
    use runique_cli::migration::types::*;
    #[test]
    fn test_parsed_schema() {
        let schema = ParsedSchema {
            table_name: "users".to_string(),
            primary_key: None,
            key_columns: vec![],
            columns: vec![],
            foreign_keys: vec![],
            indexes: vec![],
            ..ParsedSchema::default()
        };
        assert_eq!(schema.table_name, "users");
    }

    #[test]
    fn test_parsed_column() {
        let col = ParsedColumn {
            name: "id".to_string(),
            col_type: runique_cli::migration::ColumnType::Integer,
            unique: true,
            ..ParsedColumn::default()
        };
        assert_eq!(col.name, "id");
        assert!(col.unique);
    }

    #[test]
    fn test_parsed_fk() {
        let fk = ParsedFk {
            from_column: "user_id".to_string(),
            to_table: "accounts".to_string(),
            to_column: "id".to_string(),
            more_columns: Vec::new(),
            on_delete: runique_cli::migration::FkAction::Cascade,
            on_update: runique_cli::migration::FkAction::NoAction,
            name: None,
        };
        assert_eq!(fk.from_column, "user_id");
        assert_eq!(fk.to_table, "accounts");
        assert_eq!(fk.to_column, "id");
        assert_eq!(fk.on_delete, runique_cli::migration::FkAction::Cascade);
    }

    #[test]
    fn test_parsed_index() {
        let idx = ParsedIndex {
            name: "idx".to_string(),
            columns: vec!["id".to_string()],
            unique: false,
            ..ParsedIndex::default()
        };
        assert_eq!(idx.columns, vec!["id"]);
    }
}
