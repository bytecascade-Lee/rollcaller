-- 出勤状态表
CREATE TABLE IF NOT EXISTS attendance_statuses
(
    id         INTEGER PRIMARY KEY,
    name       TEXT    NOT NULL COLLATE NOCASE UNIQUE,
    color      TEXT    NOT NULL DEFAULT '#37b24d',
    is_deleted INTEGER NOT NULL DEFAULT 0,
    created_at TEXT    NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
    deleted_at TEXT
);

INSERT INTO attendance_statuses (id, name, color, is_deleted, created_at, deleted_at)
SELECT id,
       name,
       background,
       is_deleted,
       STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now'),
       deleted_at
FROM attendance_status_definition;

CREATE TRIGGER IF NOT EXISTS trg_attendance_statuses_after_update
    AFTER UPDATE
    ON attendance_statuses
BEGIN
    UPDATE attendance_statuses
    SET deleted_at = CASE
                         WHEN NEW.is_deleted = 1 AND OLD.is_deleted = 0
                             -- 执行删除，设为删除时间
                             THEN STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
                         WHEN NEW.is_deleted = 0 AND OLD.is_deleted = 1
                             -- 执行恢复，设为 NULL
                             THEN NULL
                         ELSE deleted_at
        END
    WHERE id = NEW.id;
END;

-- 记录表的外键必须改指向新表；class_id 是 V50 新增的列，一并保留
CREATE TABLE records_new
(
    id                INTEGER PRIMARY KEY,
    student_id        INTEGER NOT NULL,
    class_id          INTEGER NOT NULL DEFAULT 0,
    attendance_status INTEGER NOT NULL,
    remark            TEXT             DEFAULT NULL,
    rollcall_at       TEXT    NOT NULL,
    session_id        TEXT    NOT NULL,
    created_at        TEXT             DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at        TEXT             DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
    is_deleted        INTEGER          DEFAULT 0 NOT NULL,
    deleted_at        TEXT             DEFAULT NULL,
    FOREIGN KEY (student_id) REFERENCES students (id) ON DELETE RESTRICT,
    FOREIGN KEY (class_id) REFERENCES classes (id) ON DELETE RESTRICT,
    FOREIGN KEY (attendance_status) REFERENCES attendance_statuses (id) ON DELETE RESTRICT
);

INSERT INTO records_new (id, student_id, class_id, attendance_status, remark, rollcall_at, session_id, created_at,
                         updated_at, is_deleted, deleted_at)
SELECT id,
       student_id,
       class_id,
       attendance_status,
       remark,
       rollcall_at,
       session_id,
       created_at,
       updated_at,
       is_deleted,
       deleted_at
FROM records;

-- 该触发器引用 records；重建期间 records 不存在，先摘掉，末尾按原样装回
DROP TRIGGER IF EXISTS trg_students_sync_legacy_records_no_class;

DROP TABLE records;
ALTER TABLE records_new
    RENAME TO records;

CREATE INDEX IF NOT EXISTS idx_roll_call_at ON records (rollcall_at DESC);
CREATE INDEX IF NOT EXISTS idx_session_id ON records (session_id COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_records_class ON records (class_id, rollcall_at DESC);

CREATE TRIGGER IF NOT EXISTS trg_records_after_update
    AFTER UPDATE
    ON records
BEGIN
    UPDATE records
    SET updated_at = CASE
                         WHEN NEW.is_deleted = OLD.is_deleted
                             -- 未修改 is_deleted 字段
                             THEN STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
                         ELSE updated_at
        END,
        deleted_at = CASE
                         WHEN NEW.is_deleted = 1 AND OLD.is_deleted = 0
                             -- 执行删除，设为删除时间
                             THEN STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
                         WHEN NEW.is_deleted = 0 AND OLD.is_deleted = 1
                             -- 执行恢复，设为 NULL
                             THEN NULL
                         ELSE deleted_at
            END
    WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_students_sync_legacy_records_no_class
    AFTER UPDATE OF class_id
    ON students
    WHEN NEW.class_id <> OLD.class_id
BEGIN
    UPDATE records
    SET class_id   = NEW.class_id,
        updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
    WHERE student_id = NEW.id
      AND class_id = 0
      AND rollcall_at < (SELECT value FROM app_meta WHERE key = 'legacy_records_no_class_before');
END;

DROP TABLE attendance_status_definition;
