CREATE TABLE catalog_model_snapshots (
    model_id TEXT PRIMARY KEY REFERENCES models(id),
    payload_json TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    is_active INTEGER NOT NULL CHECK(is_active IN (0,1)),
    updated_at INTEGER NOT NULL
);
CREATE TABLE catalog_change_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL,
    model_id TEXT NOT NULL REFERENCES models(id),
    model_name TEXT NOT NULL,
    change_type TEXT NOT NULL CHECK(change_type IN ('added','updated','retired','restored')),
    field_name TEXT,
    previous_value_json TEXT,
    next_value_json TEXT,
    occurred_at INTEGER NOT NULL
);
CREATE TABLE catalog_change_event_categories (
    event_id INTEGER NOT NULL REFERENCES catalog_change_events(id),
    category_id TEXT NOT NULL,
    PRIMARY KEY(event_id,category_id)
);
CREATE INDEX catalog_category_history ON catalog_change_event_categories(category_id,event_id);
CREATE TABLE user_catalog_change_reads (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    event_id INTEGER NOT NULL REFERENCES catalog_change_events(id),
    read_at INTEGER NOT NULL,
    PRIMARY KEY(user_id,event_id)
);
CREATE INDEX catalog_event_groups ON catalog_change_events(run_id,model_id,id);
