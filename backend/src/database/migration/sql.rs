//! 编译进二进制的迁移脚本

pub(crate) struct SqlMigration {
    pub version: i64,
    pub name: &'static str,
    /// `include_str!` 的原始内容
    pub sql: &'static str,
}

pub(crate) const MIGRATIONS: &[SqlMigration] = &[
    SqlMigration {
        version: 0,
        name: "initialize schema",
        sql: include_str!("../../../../resources/database/migrations/V0__initialize-schema.sql"),
    },
    SqlMigration {
        version: 20,
        name: "create attendance_status_definition table",
        sql: include_str!("../../../../resources/database/migrations/V20__create-attendance_status_definition-table.sql"),
    },
    SqlMigration {
        version: 30,
        name: "add foreign key to attendance_status",
        sql: include_str!("../../../../resources/database/migrations/V30__add-foreign-key-to-attendance_status.sql"),
    },
    SqlMigration {
        version: 40,
        name: "convert timestamp columns to iso8601",
        sql: include_str!("../../../../resources/database/migrations/V40__convert-timestamp-columns-to-iso8601.sql"),
    },
    SqlMigration {
        version: 50,
        name: "add class and tag",
        sql: include_str!("../../../../resources/database/migrations/V50__add-class-and-tag.sql"),
    },
    SqlMigration {
        version: 60,
        name: "rebuild attendance statuses",
        sql: include_str!("../../../../resources/database/migrations/V60__rebuild-attendance-statuses.sql"),
    },
];

/// 规范化：去 BOM、CRLF -> LF、去掉文件末尾的空行
///
/// 只动"无意义的字符"：换行符与文件末尾空行。
/// **不要**逐行 trim 尾随空格——那可能改到 SQL 字符串字面量里的内容。
pub(crate) fn normalize(raw: &str) -> String {
    let body = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    body.replace("\r\n", "\n").trim_end_matches('\n').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::ext::hash_ext::HashExt;

    /// 已发布迁移的规范化文本哈希
    const FROZEN: &[(i64, &str)] = &[
        (0, "e8604196400db71af3f171bda2dd96db44b6459617b6ef230502e4470710c7c6"),
        (20, "177aaf77820dbb74f48bcd5b8d63b54083352a02079244a800a4926e00760ce1"),
        (30, "cdd1e6e2fe4ccc78e258ed456e3004171f5d1ebf41dcc5c599dec084cda63e93"),
        (40, "6dfdb82d363f5f736cd3c2d53d3f2f15686fc1940a2401d65e545aab73715e1e"),
        (50, "7aa8edbaa18e0780406e9957f81898fdc45f33ad92145fc72c253c5814374496"),
        (60, "64a0617ac3328722d47376845383a210082e9051025245f2b85a41d6149b2b6e"),
    ];

    #[test]
    fn versions_are_strictly_increasing() {
        for pair in MIGRATIONS.windows(2) {
            assert!(
                pair[0].version < pair[1].version,
                "迁移版本必须严格递增: {} -> {}",
                pair[0].version,
                pair[1].version
            );
        }
    }

    #[test]
    fn published_migrations_are_frozen() {
        assert_eq!(MIGRATIONS.len(), FROZEN.len(), "迁移脚本数量发送变化，请同步 FROZEN");
        for (version, expected) in FROZEN {
            let migration = MIGRATIONS
                .iter()
                .find(|m| m.version == *version)
                .unwrap_or_else(|| panic!("缺少 V{version}"));
            let actual = normalize(migration.sql).sha256();
            assert_eq!(
                &actual, *expected,
                "V{version}={} 的内容已被改动：原 sha256 为 {expected}，当前为 {actual}，已发布的迁移不允许修改，请新增一条",
                migration.name
            );
        }
    }

    #[test]
    fn normalize_strips_eol_noise() {
        assert_eq!(normalize("SELECT 1;\n\n\n"), "SELECT 1;");
        assert_eq!(normalize("SELECT 1;\r\n"), "SELECT 1;");
        assert_eq!(normalize("\u{feff}SELECT 1;\r\nSELECT 2;\r\n"), "SELECT 1;\nSELECT 2;");
        assert_eq!(normalize("SELECT 'a  ';\n"), "SELECT 'a  ';");
    }
}
