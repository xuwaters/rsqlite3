use crate::table_manager::{ColumnDefinition, TableBuilder, IndexDefinition};

#[derive(Debug, Clone, PartialEq)]
pub enum Dialog {
    None,
    CreateTable(CreateTableState),
    DeleteTable(DeleteTableState),
    CreateIndex(CreateIndexState),
    Confirmation(ConfirmationState),
    ExportData(ExportDialogState),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTableState {
    pub builder: TableBuilder,
    pub selected_column_index: usize,
    pub editing_field: ColumnField,
}

impl CreateTableState {
    pub fn new() -> Self {
        Self {
            builder: TableBuilder::new(),
            selected_column_index: 0,
            editing_field: ColumnField::TableName,
        }
    }

    pub fn next_field(&mut self) {
        self.editing_field = match self.editing_field {
            ColumnField::TableName => ColumnField::Name,
            ColumnField::Name => ColumnField::Type,
            ColumnField::Type => ColumnField::NotNull,
            ColumnField::NotNull => ColumnField::Default,
            ColumnField::Default => ColumnField::PrimaryKey,
            ColumnField::PrimaryKey => ColumnField::AutoIncrement,
            ColumnField::AutoIncrement => ColumnField::Name,
        };
    }

    pub fn prev_field(&mut self) {
        self.editing_field = match self.editing_field {
            ColumnField::TableName => ColumnField::AutoIncrement,
            ColumnField::Name => ColumnField::TableName,
            ColumnField::Type => ColumnField::Name,
            ColumnField::NotNull => ColumnField::Type,
            ColumnField::Default => ColumnField::NotNull,
            ColumnField::PrimaryKey => ColumnField::Default,
            ColumnField::AutoIncrement => ColumnField::PrimaryKey,
        };
    }

    pub fn next_column(&mut self) {
        if self.selected_column_index < self.builder.columns.len().saturating_sub(1) {
            self.selected_column_index += 1;
        }
    }

    pub fn prev_column(&mut self) {
        if self.selected_column_index > 0 {
            self.selected_column_index -= 1;
        }
    }

    pub fn add_column(&mut self) {
        self.builder.add_column(ColumnDefinition::new());
        self.selected_column_index = self.builder.columns.len() - 1;
    }

    pub fn remove_current_column(&mut self) {
        self.builder.remove_column(self.selected_column_index);
        if self.selected_column_index >= self.builder.columns.len() && self.selected_column_index > 0 {
            self.selected_column_index -= 1;
        }
    }

    pub fn toggle_not_null(&mut self) {
        if let Some(col) = self.builder.columns.get_mut(self.selected_column_index) {
            col.not_null = !col.not_null;
        }
    }

    pub fn toggle_primary_key(&mut self) {
        if let Some(col) = self.builder.columns.get_mut(self.selected_column_index) {
            col.is_primary_key = !col.is_primary_key;
        }
    }

    pub fn toggle_auto_increment(&mut self) {
        if let Some(col) = self.builder.columns.get_mut(self.selected_column_index) {
            col.auto_increment = !col.auto_increment;
        }
    }
}

impl Default for CreateTableState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColumnField {
    TableName,
    Name,
    Type,
    NotNull,
    Default,
    PrimaryKey,
    AutoIncrement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeleteTableState {
    pub table_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateIndexState {
    pub table_name: String,
    pub index: IndexDefinition,
    pub editing_field: IndexField,
}

impl CreateIndexState {
    pub fn new(table_name: String) -> Self {
        Self {
            table_name,
            index: IndexDefinition {
                name: String::new(),
                columns: vec![String::new()],
                unique: false,
            },
            editing_field: IndexField::Name,
        }
    }

    pub fn next_field(&mut self) {
        self.editing_field = match self.editing_field {
            IndexField::Name => IndexField::Columns,
            IndexField::Columns => IndexField::Unique,
            IndexField::Unique => IndexField::Name,
        };
    }

    pub fn toggle_unique(&mut self) {
        self.index.unique = !self.index.unique;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IndexField {
    Name,
    Columns,
    Unique,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConfirmationState {
    pub title: String,
    pub message: String,
    pub confirm_action: ConfirmAction,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfirmAction {
    DeleteTable(String),
    DropIndex(String),
}

pub const SQLITE_DATA_TYPES: &[&str] = &[
    "INTEGER",
    "TEXT",
    "REAL",
    "BLOB",
    "NUMERIC",
    "BOOLEAN",
    "DATE",
    "DATETIME",
];

#[derive(Debug, Clone, PartialEq)]
pub struct ExportDialogState {
    pub format: ExportFormat,
    pub file_path: String,
    pub include_schema: bool,
    pub editing_field: ExportField,
    pub source: ExportSource,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExportFormat {
    Csv,
    Json,
    SqlDump,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExportSource {
    CurrentResults,
    CurrentTable(String),
    AllTables,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExportField {
    Format,
    FilePath,
    IncludeSchema,
}

impl ExportDialogState {
    pub fn new(source: ExportSource) -> Self {
        let default_ext = match &source {
            ExportSource::CurrentResults | ExportSource::CurrentTable(_) => ".csv",
            ExportSource::AllTables => ".sql",
        };

        Self {
            format: ExportFormat::Csv,
            file_path: format!("export{}", default_ext),
            include_schema: true,
            editing_field: ExportField::FilePath,
            source,
        }
    }

    pub fn next_field(&mut self) {
        self.editing_field = match self.editing_field {
            ExportField::Format => ExportField::FilePath,
            ExportField::FilePath => ExportField::IncludeSchema,
            ExportField::IncludeSchema => ExportField::Format,
        };
    }

    pub fn cycle_format(&mut self) {
        self.format = match self.format {
            ExportFormat::Csv => ExportFormat::Json,
            ExportFormat::Json => ExportFormat::SqlDump,
            ExportFormat::SqlDump => ExportFormat::Csv,
        };

        // Update file extension
        let new_ext = match self.format {
            ExportFormat::Csv => ".csv",
            ExportFormat::Json => ".json",
            ExportFormat::SqlDump => ".sql",
        };

        // Replace extension
        if let Some(dot_pos) = self.file_path.rfind('.') {
            self.file_path.truncate(dot_pos);
        }
        self.file_path.push_str(new_ext);
    }

    pub fn toggle_include_schema(&mut self) {
        self.include_schema = !self.include_schema;
    }
}
