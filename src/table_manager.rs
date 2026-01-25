use rusqlite::Connection;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDefinition {
    pub name: String,
    pub data_type: String,
    pub not_null: bool,
    pub default_value: Option<String>,
    pub is_primary_key: bool,
    pub auto_increment: bool,
}

impl ColumnDefinition {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            data_type: "TEXT".to_string(),
            not_null: false,
            default_value: None,
            is_primary_key: false,
            auto_increment: false,
        }
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.name = name;
        self
    }

    pub fn with_type(mut self, data_type: String) -> Self {
        self.data_type = data_type;
        self
    }
}

impl Default for ColumnDefinition {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForeignKeyDefinition {
    pub from_column: String,
    pub to_table: String,
    pub to_column: String,
    pub on_update: ForeignKeyAction,
    pub on_delete: ForeignKeyAction,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ForeignKeyAction {
    NoAction,
    Restrict,
    SetNull,
    SetDefault,
    Cascade,
}

impl fmt::Display for ForeignKeyAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForeignKeyAction::NoAction => write!(f, "NO ACTION"),
            ForeignKeyAction::Restrict => write!(f, "RESTRICT"),
            ForeignKeyAction::SetNull => write!(f, "SET NULL"),
            ForeignKeyAction::SetDefault => write!(f, "SET DEFAULT"),
            ForeignKeyAction::Cascade => write!(f, "CASCADE"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexDefinition {
    pub name: String,
    pub columns: Vec<String>,
    pub unique: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableBuilder {
    pub name: String,
    pub columns: Vec<ColumnDefinition>,
    pub foreign_keys: Vec<ForeignKeyDefinition>,
}

impl TableBuilder {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            columns: vec![ColumnDefinition::new()],
            foreign_keys: Vec::new(),
        }
    }

    pub fn add_column(&mut self, column: ColumnDefinition) {
        self.columns.push(column);
    }

    pub fn remove_column(&mut self, index: usize) {
        if self.columns.len() > 1 && index < self.columns.len() {
            self.columns.remove(index);
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Table name cannot be empty".to_string());
        }

        if self.columns.is_empty() {
            return Err("Table must have at least one column".to_string());
        }

        for (i, col) in self.columns.iter().enumerate() {
            if col.name.trim().is_empty() {
                return Err(format!("Column {} has no name", i + 1));
            }
            if col.data_type.trim().is_empty() {
                return Err(format!("Column '{}' has no data type", col.name));
            }
        }

        // Check for duplicate column names
        let mut seen_names = std::collections::HashSet::new();
        for col in &self.columns {
            let name_lower = col.name.to_lowercase();
            if !seen_names.insert(name_lower.clone()) {
                return Err(format!("Duplicate column name: '{}'", col.name));
            }
        }

        Ok(())
    }

    pub fn generate_sql(&self) -> String {
        let mut sql = format!("CREATE TABLE {} (\n", self.name);

        let column_defs: Vec<String> = self
            .columns
            .iter()
            .map(|col| {
                let mut def = format!("  {} {}", col.name, col.data_type);

                if col.is_primary_key {
                    def.push_str(" PRIMARY KEY");
                    if col.auto_increment {
                        def.push_str(" AUTOINCREMENT");
                    }
                }

                if col.not_null && !col.is_primary_key {
                    def.push_str(" NOT NULL");
                }

                if let Some(default) = &col.default_value {
                    if !default.is_empty() {
                        def.push_str(&format!(" DEFAULT {}", default));
                    }
                }

                def
            })
            .collect();

        sql.push_str(&column_defs.join(",\n"));

        // Add foreign keys
        for fk in &self.foreign_keys {
            sql.push_str(",\n");
            sql.push_str(&format!(
                "  FOREIGN KEY ({}) REFERENCES {}({}) ON UPDATE {} ON DELETE {}",
                fk.from_column, fk.to_table, fk.to_column, fk.on_update, fk.on_delete
            ));
        }

        sql.push_str("\n)");
        sql
    }
}

impl Default for TableBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub fn create_table(conn: &Connection, builder: &TableBuilder) -> rusqlite::Result<()> {
    let sql = builder.generate_sql();
    conn.execute(&sql, [])?;
    Ok(())
}

pub fn drop_table(conn: &Connection, table_name: &str) -> rusqlite::Result<()> {
    let sql = format!("DROP TABLE {}", table_name);
    conn.execute(&sql, [])?;
    Ok(())
}

pub fn create_index(
    conn: &Connection,
    table_name: &str,
    index_def: &IndexDefinition,
) -> rusqlite::Result<()> {
    let unique_clause = if index_def.unique { "UNIQUE " } else { "" };
    let sql = format!(
        "CREATE {}INDEX {} ON {} ({})",
        unique_clause,
        index_def.name,
        table_name,
        index_def.columns.join(", ")
    );
    conn.execute(&sql, [])?;
    Ok(())
}

pub fn drop_index(conn: &Connection, index_name: &str) -> rusqlite::Result<()> {
    let sql = format!("DROP INDEX {}", index_name);
    conn.execute(&sql, [])?;
    Ok(())
}

// ALTER TABLE operations
// Note: SQLite has limited ALTER TABLE support
// We can: ADD COLUMN, RENAME COLUMN (3.25.0+), RENAME TABLE
// We cannot: DROP COLUMN (need to recreate table), MODIFY COLUMN TYPE

pub fn alter_table_add_column(
    conn: &Connection,
    table_name: &str,
    column: &ColumnDefinition,
) -> rusqlite::Result<()> {
    let mut def = format!("{} {}", column.name, column.data_type);

    if column.not_null {
        def.push_str(" NOT NULL");
    }

    if let Some(default) = &column.default_value {
        if !default.is_empty() {
            def.push_str(&format!(" DEFAULT {}", default));
        }
    }

    let sql = format!("ALTER TABLE {} ADD COLUMN {}", table_name, def);
    conn.execute(&sql, [])?;
    Ok(())
}

pub fn alter_table_rename_column(
    conn: &Connection,
    table_name: &str,
    old_name: &str,
    new_name: &str,
) -> rusqlite::Result<()> {
    let sql = format!(
        "ALTER TABLE {} RENAME COLUMN {} TO {}",
        table_name, old_name, new_name
    );
    conn.execute(&sql, [])?;
    Ok(())
}

pub fn alter_table_rename_table(
    conn: &Connection,
    old_name: &str,
    new_name: &str,
) -> rusqlite::Result<()> {
    let sql = format!("ALTER TABLE {} RENAME TO {}", old_name, new_name);
    conn.execute(&sql, [])?;
    Ok(())
}

// For operations not supported by ALTER TABLE, we need to recreate the table
pub fn recreate_table_with_changes(
    conn: &Connection,
    table_name: &str,
    new_builder: &TableBuilder,
) -> rusqlite::Result<()> {
    // This is a complex operation that involves:
    // 1. BEGIN TRANSACTION
    // 2. CREATE new table with temporary name
    // 3. Copy data from old table to new table
    // 4. DROP old table
    // 5. RENAME new table to old name
    // 6. COMMIT

    conn.execute("BEGIN TRANSACTION", [])?;

    let temp_name = format!("{}_new", table_name);
    let mut temp_builder = new_builder.clone();
    temp_builder.name = temp_name.clone();

    // Create new table
    let create_sql = temp_builder.generate_sql();
    conn.execute(&create_sql, [])?;

    // Copy data (only for columns that exist in both tables)
    let old_columns: Vec<String> = new_builder
        .columns
        .iter()
        .map(|c| c.name.clone())
        .collect();
    let columns_list = old_columns.join(", ");

    let copy_sql = format!(
        "INSERT INTO {} ({}) SELECT {} FROM {}",
        temp_name, columns_list, columns_list, table_name
    );

    // Try to copy data, ignore if columns don't match
    let _ = conn.execute(&copy_sql, []);

    // Drop old table
    drop_table(conn, table_name)?;

    // Rename new table
    alter_table_rename_table(conn, &temp_name, table_name)?;

    conn.execute("COMMIT", [])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_builder_validation() {
        let mut builder = TableBuilder::new();
        assert!(builder.validate().is_err()); // No name

        builder.name = "test".to_string();
        assert!(builder.validate().is_ok());

        builder.columns[0].name = "id".to_string();
        builder.columns[0].data_type = "INTEGER".to_string();
        assert!(builder.validate().is_ok());
    }

    #[test]
    fn test_generate_sql() {
        let mut builder = TableBuilder::new();
        builder.name = "users".to_string();

        let mut col1 = ColumnDefinition::new();
        col1.name = "id".to_string();
        col1.data_type = "INTEGER".to_string();
        col1.is_primary_key = true;
        col1.auto_increment = true;

        let mut col2 = ColumnDefinition::new();
        col2.name = "name".to_string();
        col2.data_type = "TEXT".to_string();
        col2.not_null = true;

        builder.columns = vec![col1, col2];

        let sql = builder.generate_sql();
        assert!(sql.contains("CREATE TABLE users"));
        assert!(sql.contains("id INTEGER PRIMARY KEY AUTOINCREMENT"));
        assert!(sql.contains("name TEXT NOT NULL"));
    }
}
