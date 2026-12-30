//! In-memory global search index over notes and table cells.

use crate::note_search::GlobalSearchHit;
use crate::table::TableId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TableCellDoc {
    table_id: TableId,
    table_name: String,
    column: u32,
    row: u32,
    text: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GlobalSearchIndex {
    table_cells: Vec<TableCellDoc>,
}

impl GlobalSearchIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn replace_table_cells(
        &mut self,
        table_id: TableId,
        table_name: &str,
        cells: Vec<(u32, u32, String)>,
    ) {
        self.table_cells.retain(|doc| doc.table_id != table_id);
        for (column, row, text) in cells {
            if !text.trim().is_empty() {
                self.table_cells.push(TableCellDoc {
                    table_id,
                    table_name: table_name.to_string(),
                    column,
                    row,
                    text,
                });
            }
        }
    }

    pub fn remove_table(&mut self, table_id: TableId) {
        self.table_cells.retain(|doc| doc.table_id != table_id);
    }

    pub fn search_tables(&self, query: &str, limit: usize) -> Vec<GlobalSearchHit> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for doc in &self.table_cells {
            if doc.text.to_lowercase().contains(&needle) {
                hits.push(GlobalSearchHit::from_cell(
                    doc.table_id,
                    &doc.table_name,
                    doc.column,
                    doc.row,
                    &doc.text,
                ));
                if hits.len() >= limit {
                    break;
                }
            }
        }
        hits
    }

    pub fn load_from_disk(path: &std::path::Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn save_to_disk(&self, path: &std::path::Path) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string(self) {
            let _ = std::fs::write(path, text);
        }
    }
}
