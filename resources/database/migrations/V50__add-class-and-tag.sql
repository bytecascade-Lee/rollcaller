-- 班级与标签

-- 班级表
CREATE TABLE IF NOT EXISTS classes
(
    id          INTEGER PRIMARY KEY,
    name        TEXT    NOT NULL COLLATE NOCASE,
    color       TEXT    NOT NULL DEFAULT '#202020',
    created_at  TEXT    NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT
);

-- 归档/恢复时维护 archived_at
CREATE TRIGGER IF NOT EXISTS trg_classes_after_update
    AFTER UPDATE
    ON classes
BEGIN
    UPDATE classes
    SET archived_at = CASE
                          WHEN NEW.is_archived = 1 AND OLD.is_archived = 0
                              -- 执行归档，设为归档时间
                              THEN STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
                          WHEN NEW.is_archived = 0 AND OLD.is_archived = 1
                              -- 执行恢复，设为 NULL
                              THEN NULL
                          ELSE archived_at
        END
    WHERE id = NEW.id;
END;

-- 未归档班级之间不可重名
CREATE UNIQUE INDEX IF NOT EXISTS idx_classes_name_active
    ON classes (name COLLATE NOCASE)
    WHERE is_archived = 0;

-- 默认班级
INSERT OR IGNORE INTO classes (id, name, color)
VALUES (0, 'DEFAULT', '#202020');

-- 标签表
CREATE TABLE IF NOT EXISTS tags
(
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL COLLATE NOCASE UNIQUE,
    color      TEXT NOT NULL DEFAULT '#202020',
    created_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

-- 学生标签表
CREATE TABLE IF NOT EXISTS students_tags
(
    student_id INTEGER NOT NULL REFERENCES students (id) ON DELETE CASCADE,
    tag_id     INTEGER NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    PRIMARY KEY (student_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_students_tags_tag ON students_tags (tag_id);

ALTER TABLE students
    ADD COLUMN class_id INTEGER NOT NULL DEFAULT 0
        REFERENCES classes (id) ON DELETE RESTRICT;

CREATE INDEX IF NOT EXISTS idx_students_class_id ON students (class_id);

ALTER TABLE records
    ADD COLUMN class_id INTEGER NOT NULL DEFAULT 0
        REFERENCES classes (id) ON DELETE RESTRICT;

CREATE INDEX IF NOT EXISTS idx_records_class ON records (class_id, rollcall_at DESC);

-- 遗留记录分界线
INSERT OR IGNORE INTO app_meta (key, value)
VALUES ('legacy_records_no_class_before', STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now'));

-- 学生第一次换班时，把处于「默认班级」的旧记录同步到新班级
CREATE TRIGGER IF NOT EXISTS trg_students_sync_legacy_records_no_class
    AFTER UPDATE OF class_id
    ON students
    WHEN NEW.class_id <> OLD.class_id
BEGIN
    UPDATE records
    SET class_id = NEW.class_id,
        updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
    WHERE student_id = NEW.id
      AND class_id = 0
      AND rollcall_at < (SELECT value FROM app_meta WHERE key = 'legacy_records_no_class_before');
END;
