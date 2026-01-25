#[derive(Debug, Default)]
pub struct Editor {
    pub lines: Vec<String>,
    pub cursor: (usize, usize), // (row, col)
}

impl Editor {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor: (0, 0),
        }
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.cursor
    }

    pub fn set_text(&mut self, text: String) {
        self.lines = text.lines().map(|s| s.to_string()).collect();
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cursor = (self.lines.len() - 1, self.lines.last().unwrap().len());
    }

    pub fn insert_char(&mut self, c: char) {
        let (row, col) = self.cursor;
        self.lines[row].insert(col, c);
        self.cursor.1 += 1;
    }

    pub fn insert_str(&mut self, s: &str) {
        let (row, col) = self.cursor;
        self.lines[row].insert_str(col, s);
        self.cursor.1 += s.len();
    }

    pub fn backspace(&mut self) {
        let (row, col) = self.cursor;
        if col > 0 {
            self.lines[row].remove(col - 1);
            self.cursor.1 -= 1;
        } else if row > 0 {
            let current_line = self.lines.remove(row);
            let prev_len = self.lines[row - 1].len();
            self.lines[row - 1].push_str(&current_line);
            self.cursor = (row - 1, prev_len);
        }
    }

    pub fn enter(&mut self) {
        let (row, col) = self.cursor;
        let new_line = self.lines[row].split_off(col);
        self.lines.insert(row + 1, new_line);
        self.cursor = (row + 1, 0);
    }

    pub fn move_cursor_left(&mut self) {
        let (row, col) = self.cursor;
        if col > 0 {
            self.cursor.1 -= 1;
        } else if row > 0 {
            self.cursor = (row - 1, self.lines[row - 1].len());
        }
    }

    pub fn move_cursor_right(&mut self) {
        let (row, col) = self.cursor;
        if col < self.lines[row].len() {
            self.cursor.1 += 1;
        } else if row < self.lines.len() - 1 {
            self.cursor = (row + 1, 0);
        }
    }

    pub fn move_cursor_up(&mut self) {
        let (row, col) = self.cursor;
        if row > 0 {
            let new_row = row - 1;
            let new_col = std::cmp::min(col, self.lines[new_row].len());
            self.cursor = (new_row, new_col);
        }
    }

    pub fn move_cursor_down(&mut self) {
        let (row, col) = self.cursor;
        if row < self.lines.len() - 1 {
            let new_row = row + 1;
            let new_col = std::cmp::min(col, self.lines[new_row].len());
            self.cursor = (new_row, new_col);
        }
    }
}
