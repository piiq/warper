use diesel::{
    Connection, QueryableByName, RunQueryDsl, SqliteConnection,
    connection::SimpleConnection,
    migration::{Migration, MigrationSource},
    sql_types::{Binary, Integer, Nullable, Text},
    sqlite::Sqlite,
};
use diesel_migrations::MigrationHarness;
use serde_json::json;

const CLEANUP_VERSION: &str = "202612011536350000";

#[derive(Debug, PartialEq, QueryableByName)]
struct SavedBlock {
    #[diesel(sql_type = Integer)]
    id: i32,
    #[diesel(sql_type = Binary)]
    stylized_command: Vec<u8>,
    #[diesel(sql_type = Binary)]
    stylized_output: Vec<u8>,
    #[diesel(sql_type = Nullable<Text>)]
    prompt_snapshot: Option<String>,
}

fn saved_blocks(conn: &mut SqliteConnection) -> Vec<SavedBlock> {
    diesel::sql_query(
        "SELECT id, stylized_command, stylized_output, prompt_snapshot FROM blocks ORDER BY id",
    )
    .load(conn)
    .expect("saved blocks should be readable")
}

#[test]
fn removes_obsolete_prompt_chips_and_preserves_terminal_state() {
    let mut conn = SqliteConnection::establish(":memory:").expect("database should open");
    conn.batch_execute(
        "CREATE TABLE __diesel_schema_migrations (
            version VARCHAR(50) PRIMARY KEY NOT NULL,
            run_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .expect("migration tracking table should be created");
    let previous_migrations: Vec<Box<dyn Migration<Sqlite>>> = persistence::MIGRATIONS
        .migrations()
        .expect("migrations should be available")
        .into_iter()
        .filter(|migration| migration.name().version().to_string().as_str() < CLEANUP_VERSION)
        .collect();
    conn.run_migrations(&previous_migrations)
        .expect("previous migrations should apply");

    let directory = json!({
        "kind": "WorkingDirectory", "value": "/work/project", "on_click_values": []
    });
    let branch = json!({
        "kind": "ShellGitBranch", "value": "main", "on_click_values": ["main", "topic"]
    });
    let custom = json!({
        "kind": {"Custom": {"title": "project"}}, "value": "local", "on_click_values": []
    });
    let ssh = json!({"kind": "Ssh", "value": null, "on_click_values": []});
    let subshell = json!({"kind": "Subshell", "value": null, "on_click_values": []});
    let legacy_ssh = json!({"kind": "RemoteLogin", "value": null, "on_click_values": []});
    let default_snapshot = json!({
        "chips": [ssh, directory, subshell, branch],
        "same_line_prompt_enabled": false, "separator": "None"
    });
    let expected_default = json!({
        "chips": [directory, branch],
        "same_line_prompt_enabled": false, "separator": "None"
    });
    let custom_snapshot = json!({
        "chips": [custom, legacy_ssh, subshell, directory, ssh],
        "same_line_prompt_enabled": true, "separator": "ChevronSymbol"
    });
    let expected_custom = json!({
        "chips": [custom, directory],
        "same_line_prompt_enabled": true, "separator": "ChevronSymbol"
    });
    let obsolete_only = json!({
        "chips": [ssh, subshell], "same_line_prompt_enabled": false, "separator": "DollarSign"
    });
    let expected_empty = json!({
        "chips": [], "same_line_prompt_enabled": false, "separator": "DollarSign"
    });
    let retained = serde_json::to_string_pretty(&expected_custom).unwrap();
    let snapshots = [
        Some(default_snapshot.to_string()),
        Some(custom_snapshot.to_string()),
        Some(obsolete_only.to_string()),
        None,
        Some(retained),
        Some("invalid snapshot JSON".to_owned()),
    ];
    for (index, snapshot) in snapshots.iter().enumerate() {
        diesel::sql_query(
            "INSERT INTO blocks (
                id, pane_leaf_uuid, stylized_command, stylized_output, exit_code, did_execute,
                is_background, honor_ps1, block_id, prompt_snapshot
             ) VALUES (?, X'01', X'6563686F', X'726573756C74', 0, 1, 0, 0, '', ?)",
        )
        .bind::<Integer, _>(index as i32)
        .bind::<Nullable<Text>, _>(snapshot.as_deref())
        .execute(&mut conn)
        .expect("fixture block should be inserted");
    }
    let before = saved_blocks(&mut conn);
    let applied = conn
        .run_pending_migrations(persistence::MIGRATIONS)
        .expect("prompt snapshot cleanup should apply");
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0].to_string(), CLEANUP_VERSION);

    let after = saved_blocks(&mut conn);
    assert_eq!(after.len(), before.len());
    for (old, new) in before.iter().zip(&after) {
        assert_eq!(new.id, old.id);
        assert_eq!(new.stylized_command, old.stylized_command);
        assert_eq!(new.stylized_output, old.stylized_output);
    }
    for (block, expected) in after
        .iter()
        .zip([expected_default, expected_custom, expected_empty])
    {
        let actual: serde_json::Value =
            serde_json::from_str(block.prompt_snapshot.as_ref().unwrap()).unwrap();
        assert_eq!(actual, expected);
    }
    assert_eq!(after[3..], before[3..]);
    assert!(
        conn.run_pending_migrations(persistence::MIGRATIONS)
            .expect("subsequent startup should succeed")
            .is_empty()
    );
    assert_eq!(saved_blocks(&mut conn), after);

    conn.revert_last_migration(persistence::MIGRATIONS)
        .expect("cleanup version should be revertible without restoring removed chips");
    conn.run_pending_migrations(persistence::MIGRATIONS)
        .expect("cleanup should be safe to reapply");
    assert_eq!(saved_blocks(&mut conn), after);
}
