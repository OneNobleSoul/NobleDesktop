//! Turns the words that text recognition finds in a picture into text: lines, or a table when the
//! words stand in columns.

use serde::{Deserialize, Serialize};

/// A recognised word with its place in pixels of the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// A language of Windows that can be recognised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OcrLanguage {
    /// Such as `de-DE`.
    pub tag: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ScreenTextForm {
    #[default]
    Lines,
    Table,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ScreenText {
    /// The form that suits the picture better.
    pub form: ScreenTextForm,
    pub lines: String,
    /// Cells separated by tabs, empty without columns.
    pub table: String,
}

/// The text that was copied last, for the panel where it can be edited.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScreenTextResult {
    #[serde(flatten)]
    pub text: ScreenText,
    /// Looks like a password, so it is not in the history.
    pub secret: bool,
    /// Unix milliseconds.
    pub at: i64,
}

/// Words of one row with a larger gap between them than this, in heights of the row, are in different cells.
/// Between the words of a sentence it is at most one, even in a fixed-width font.
const CELL_GAP: f32 = 1.2;

/// Cells of a table are short. Text in newspaper columns has more words in each line.
const MAX_CELL_WORDS: usize = 3;

/// Words that stand next to each other, with the box around them.
#[derive(Debug, Clone, Default)]
struct Cell {
    text: String,
    words: usize,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Cell {
    fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// Empty space between this cell and another one in the same row.
    fn gap(&self, other: &Self) -> f32 {
        (other.left - self.right).max(self.left - other.right)
    }

    /// Whether both share more than half of the height of the lower one.
    fn shares_row(&self, other: &Self) -> bool {
        let overlap = self.bottom.min(other.bottom) - self.top.max(other.top);
        overlap > self.height().min(other.height()) / 2.0
    }

    /// How much of the width both have in common.
    fn common_width(&self, (left, right): (f32, f32)) -> f32 {
        self.right.min(right) - self.left.max(left)
    }

    fn append(&mut self, other: &Self, is_dense: bool) {
        let both_latin =
            self.text.ends_with(|c: char| c.is_ascii_alphanumeric()) && other.text.starts_with(|c: char| c.is_ascii_alphanumeric());
        if !self.text.is_empty() && (!is_dense || both_latin) {
            self.text.push(' ');
        }
        self.text.push_str(&other.text);
        self.words += other.words;
        self.left = self.left.min(other.left);
        self.top = self.top.min(other.top);
        self.right = self.right.max(other.right);
        self.bottom = self.bottom.max(other.bottom);
    }
}

/// Puts the words in reading order. Words share a row when they overlap by more than half of the
/// lower one. Columns are the spans the cells of different rows have in common, an empty cell keeps
/// its tab and tabs at the end of a row go. Text in newspaper columns is read one column after the
/// other. Chinese and Japanese (`tag` `zh*`, `ja*`) have no spaces between words.
pub fn layout(lines: &[Vec<OcrWord>], tag: &str) -> ScreenText {
    let language = tag.split('-').next().unwrap_or_default();
    let is_dense = matches!(language, "zh" | "ja");
    let rows = rows(lines, is_dense, matches!(language, "ar" | "fa" | "he" | "ug" | "ur"));

    let columns = columns(&rows);
    if columns.len() < 2 {
        return ScreenText {
            lines: paragraphs(&merged(&rows, is_dense)),
            ..ScreenText::default()
        };
    }
    let table = rows.iter().map(|row| tabbed(row, &columns)).collect::<Vec<_>>().join("\n");
    let words = median(wide(&rows).flatten().map(|cell| length(cell, is_dense) as f32).collect());
    if words <= MAX_CELL_WORDS as f32 {
        ScreenText {
            form: ScreenTextForm::Table,
            lines: paragraphs(&merged(&rows, is_dense)),
            table,
        }
    } else {
        ScreenText {
            form: ScreenTextForm::Lines,
            lines: paragraphs(&by_column(rows, &columns, is_dense)),
            table,
        }
    }
}

/// Cells of each row from left to right, rows from top to bottom.
fn rows(lines: &[Vec<OcrWord>], is_dense: bool, is_rtl: bool) -> Vec<Vec<Cell>> {
    let mut cells: Vec<Cell> = lines.iter().flat_map(|line| split(line, is_dense, is_rtl)).collect();
    cells.sort_by(|a, b| (a.top + a.bottom).total_cmp(&(b.top + b.bottom)));
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    for cell in cells {
        match rows.last_mut() {
            // Only compared with the first one, so a slanted picture does not pull rows together.
            Some(row) if row[0].shares_row(&cell) => row.push(cell),
            _ => rows.push(vec![cell]),
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.left.total_cmp(&b.left));
        // The engine sometimes makes two lines of one.
        row.dedup_by(|next, cell| {
            let is_close = cell.gap(next) <= CELL_GAP * cell.height().max(next.height());
            if is_close {
                cell.append(next, is_dense);
            }
            is_close
        });
    }
    rows
}

/// Cuts a line of the engine where a wide gap is.
fn split(line: &[OcrWord], is_dense: bool, is_rtl: bool) -> Vec<Cell> {
    let words: Vec<Cell> = line.iter().filter_map(|word| single(word, is_rtl)).collect();
    let height = words.iter().map(Cell::height).fold(0.0, f32::max);
    let mut cells: Vec<Cell> = Vec::new();
    for word in words {
        match cells.last_mut() {
            Some(cell) if cell.gap(&word) <= CELL_GAP * height => cell.append(&word, is_dense),
            _ => cells.push(word),
        }
    }
    cells
}

/// `None` for a word without text or place, which no engine should report.
fn single(word: &OcrWord, is_rtl: bool) -> Option<Cell> {
    let text: String = word.text.chars().filter(|c| !c.is_control()).collect();
    let text = text.trim();
    let is_placed = [word.x, word.y, word.w, word.h].iter().all(|n| n.is_finite()) && word.w > 0.0 && word.h > 0.0;
    // Seen in a mirror, a language from right to left is like any other.
    let left = if is_rtl { -(word.x + word.w) } else { word.x };
    (is_placed && !text.is_empty()).then(|| Cell {
        text: text.to_owned(),
        words: 1,
        left,
        top: word.y,
        right: left + word.w,
        bottom: word.y + word.h,
    })
}

/// Rows with more than one cell.
fn wide(rows: &[Vec<Cell>]) -> impl Iterator<Item = &Vec<Cell>> {
    rows.iter().filter(|row| row.len() > 1)
}

/// Left and right edge of every column. Less than two unless at least two rows have cells in two of them.
fn columns(rows: &[Vec<Cell>]) -> Vec<(f32, f32)> {
    let mut spans: Vec<(f32, f32)> = wide(rows).flatten().map(|cell| (cell.left, cell.right)).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans.dedup_by(|next, column| {
        let is_same = next.0 < column.1;
        if is_same {
            column.1 = column.1.max(next.1);
        }
        is_same
    });
    let shared = spans.iter().filter(|span| {
        wide(rows)
            .filter(|row| row.iter().any(|cell| cell.common_width(**span) > 0.0))
            .count()
            > 1
    });
    if shared.count() < 2 {
        spans.clear();
    }
    spans
}

/// The first column the cell reaches into, or the nearest one.
fn column_of(cell: &Cell, columns: &[(f32, f32)]) -> usize {
    let nearest = || {
        let widths = columns
            .iter()
            .enumerate()
            .map(|(index, column)| (index, cell.common_width(*column)));
        widths.max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(index, _)| index)
    };
    columns
        .iter()
        .position(|column| cell.common_width(*column) > 0.0)
        .unwrap_or_else(nearest)
}

fn tabbed(row: &[Cell], columns: &[(f32, f32)]) -> String {
    let mut cells = vec![String::new(); columns.len()];
    for cell in row {
        let text = &mut cells[column_of(cell, columns)];
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&cell.text);
    }
    cells.join("\t").trim_end_matches('\t').to_owned()
}

/// Every row as one line.
fn merged(rows: &[Vec<Cell>], is_dense: bool) -> Vec<Cell> {
    rows.iter().map(|row| join(row, is_dense)).collect()
}

fn join(row: &[Cell], is_dense: bool) -> Cell {
    let mut line = row[0].clone();
    row[1..].iter().for_each(|cell| line.append(cell, is_dense));
    line
}

/// Reads one column after the other. A line across several columns, such as a heading, comes between
/// what is above and below it.
fn by_column(rows: Vec<Vec<Cell>>, columns: &[(f32, f32)], is_dense: bool) -> Vec<Cell> {
    let mut lines = Vec::new();
    let mut open: Vec<Vec<Cell>> = vec![Vec::new(); columns.len()];
    for row in rows {
        let is_heading = |cell: &Cell| columns.iter().filter(|column| cell.common_width(**column) > 0.0).count() > 1;
        if row.iter().any(is_heading) {
            lines.extend(open.iter_mut().flat_map(std::mem::take));
            lines.push(join(&row, is_dense));
        } else {
            for cell in row {
                open[column_of(&cell, columns)].push(cell);
            }
        }
    }
    lines.extend(open.into_iter().flatten());
    lines
}

/// One line each, with an empty one where a new paragraph or column begins.
fn paragraphs(lines: &[Cell]) -> String {
    let height = median(lines.iter().map(Cell::height).collect());
    let gaps = || lines.windows(2).map(|pair| pair[1].top - pair[0].bottom);
    // The lines of a menu stand far apart without being paragraphs.
    let usual = gaps().filter(|gap| *gap > -height).fold(f32::INFINITY, f32::min);
    let mut text = lines.first().map(|line| line.text.clone()).unwrap_or_default();
    for (gap, line) in gaps().zip(&lines[1.min(lines.len())..]) {
        let is_new = (gap > height && gap > 1.5 * usual) || gap < -height;
        text.push_str(if is_new { "\n\n" } else { "\n" });
        text.push_str(&line.text);
    }
    text
}

/// Words of a cell. The engine reports every Chinese or Japanese character as a word of its own.
fn length(cell: &Cell, is_dense: bool) -> usize {
    if is_dense {
        cell.text.chars().count().div_ceil(4)
    } else {
        cell.words
    }
}

fn median(mut numbers: Vec<f32>) -> f32 {
    numbers.sort_by(f32::total_cmp);
    numbers.get(numbers.len() / 2).copied().unwrap_or_default()
}

/// Most pixels of a picture that is read. Enlarging more would take long and a lot of memory.
const MAX_PIXELS: f64 = 40_000_000.0;

/// How much to enlarge a picture before it is read. Small text on a screen with a low scale needs
/// it most. No side of the result may be longer than `max_side`, so it can be below 1.
pub fn factor(width: u32, height: u32, monitor_scale: f64, max_side: u32) -> f64 {
    let (width, height) = (f64::from(width.max(1)), f64::from(height.max(1)));
    let wanted = if monitor_scale > 0.0 {
        (2.0 / monitor_scale).clamp(1.0, 2.0)
    } else {
        2.0
    };
    wanted
        .min(f64::from(max_side) / width.max(height))
        .min((MAX_PIXELS / (width * height)).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of 10 pixel high text at a place, 6 pixels for each letter and 4 between words.
    fn line(x: f32, y: f32, text: &str) -> Vec<OcrWord> {
        let mut left = x;
        text.split(' ')
            .map(|word| {
                let w = 6.0 * word.chars().count() as f32;
                let x = left;
                left += w + 4.0;
                OcrWord {
                    text: word.into(),
                    x,
                    y,
                    w,
                    h: 10.0,
                }
            })
            .collect()
    }

    fn lines(text: &str) -> ScreenText {
        ScreenText {
            lines: text.into(),
            ..ScreenText::default()
        }
    }

    #[test]
    fn paragraphs_keep_their_lines() {
        let text = [
            line(0.0, 0.0, "The first line of a text"),
            line(0.0, 14.0, "and its second one."),
            line(0.0, 48.0, "A new paragraph."),
        ];
        assert_eq!(
            layout(&text, "en-US"),
            lines("The first line of a text\nand its second one.\n\nA new paragraph.")
        );
    }

    #[test]
    fn evenly_spaced_lines_are_no_paragraphs() {
        let menu = [
            line(0.0, 0.0, "New"),
            line(0.0, 32.0, "Open"),
            line(0.0, 64.0, "Save"),
            line(0.0, 120.0, "Quit"),
        ];
        assert_eq!(layout(&menu, "en"), lines("New\nOpen\nSave\n\nQuit"));
    }

    #[test]
    fn rows_are_sorted_from_top_to_bottom() {
        let text = [line(0.0, 40.0, "three"), line(0.0, 0.0, "one"), line(0.0, 20.0, "two")];
        assert_eq!(layout(&text, "en"), lines("one\ntwo\nthree"));
    }

    #[test]
    fn a_table_has_tabs_and_keeps_empty_cells() {
        let table = [
            line(0.0, 0.0, "Item"),
            line(100.0, 0.0, "Count"),
            line(200.0, 0.0, "Price"),
            line(0.0, 20.0, "Green tea"),
            line(212.0, 21.0, "4,50"),
            line(0.0, 40.0, "Milk"),
            line(112.0, 41.0, "2"),
        ];
        let text = layout(&table, "en-US");
        assert_eq!(text.form, ScreenTextForm::Table);
        assert_eq!(text.table, "Item\tCount\tPrice\nGreen tea\t\t4,50\nMilk\t2");
        assert_eq!(text.lines, "Item Count Price\nGreen tea 4,50\nMilk 2");
    }

    #[test]
    fn a_table_is_found_when_the_engine_reads_whole_rows() {
        let row = |y, cells: [&str; 2]| [line(0.0, y, cells[0]), line(100.0, y, cells[1])].concat();
        let table = [
            line(0.0, 0.0, "Invoice 4711 of this year"),
            row(20.0, ["Tea", "4,50"]),
            row(40.0, ["Milk", "1,20"]),
        ];
        let text = layout(&table, "de-DE");
        assert_eq!(text.form, ScreenTextForm::Table);
        assert_eq!(text.table, "Invoice 4711 of this year\nTea\t4,50\nMilk\t1,20");
    }

    #[test]
    fn a_single_row_with_a_gap_is_no_table() {
        let row = [line(0.0, 0.0, "Name"), line(200.0, 0.0, "Value"), line(0.0, 20.0, "Something else")];
        assert_eq!(layout(&row, "en"), lines("Name Value\nSomething else"));
    }

    #[test]
    fn gaps_at_different_places_are_no_columns() {
        let text = [
            line(0.0, 0.0, "one two three"),
            line(120.0, 0.0, "four five"),
            line(0.0, 20.0, "one two three four five six"),
            line(190.0, 20.0, "seven"),
            line(60.0, 40.0, "one two three four five"),
            line(230.0, 40.0, "six"),
        ];
        let text = layout(&text, "en");
        assert_eq!((text.form, text.table.as_str()), (ScreenTextForm::Lines, ""));
    }

    #[test]
    fn text_in_newspaper_columns_is_not_mixed() {
        let page = [
            line(0.0, 0.0, "News of a day without any other news at all today"),
            line(0.0, 20.0, "This is the left column"),
            line(250.0, 20.0, "This is the right column"),
            line(0.0, 34.0, "and it goes on here."),
            line(250.0, 34.0, "which goes on as well."),
            line(0.0, 48.0, "It is longer."),
        ];
        let text = layout(&page, "en");
        assert_eq!(text.form, ScreenTextForm::Lines);
        assert_eq!(
            text.lines,
            "News of a day without any other news at all today\n\
             This is the left column\nand it goes on here.\nIt is longer.\n\n\
             This is the right column\nwhich goes on as well."
        );
        assert!(
            text.table.contains("This is the left column\tThis is the right column"),
            "{}",
            text.table
        );
    }

    #[test]
    fn chinese_and_japanese_have_no_spaces() {
        let characters = |text: &str| text.chars().flat_map(|c| [c.to_string(), " ".into()]).collect::<String>();
        let text = [line(0.0, 0.0, characters("文字認識").trim())];
        assert_eq!(layout(&text, "ja"), lines("文字認識"));
        assert_eq!(layout(&text, "zh-Hans-CN"), lines("文字認識"));
        assert_eq!(layout(&text, "ko"), lines("文 字 認 識"));
        let mixed = [line(0.0, 0.0, "打 开 Windows 11 吧")];
        assert_eq!(layout(&mixed, "zh-Hans-CN"), lines("打开Windows 11吧"));
    }

    #[test]
    fn arabic_goes_from_right_to_left() {
        let word = |text: &str, x: f32, y: f32| OcrWord {
            text: text.into(),
            x,
            y,
            w: 30.0,
            h: 10.0,
        };
        let rows = [
            vec![word("ب", 160.0, 0.0), word("ت", 10.0, 0.0)],
            vec![word("د", 160.0, 20.0)],
            vec![word("ر", 10.0, 20.0)],
        ];
        assert_eq!(layout(&rows, "ar-SA").table, "ب\tت\nد\tر");
    }

    #[test]
    fn nothing_and_nonsense_do_no_harm() {
        assert_eq!(layout(&[], ""), ScreenText::default());
        assert_eq!(layout(&[vec![], vec![]], "de-DE"), ScreenText::default());
        let word = |text: &str, x: f32, y: f32, w: f32, h: f32| {
            vec![OcrWord {
                text: text.into(),
                x,
                y,
                w,
                h,
            }]
        };
        let broken = [
            word("a", f32::NAN, 0.0, 5.0, 5.0),
            word("b", 0.0, f32::INFINITY, 5.0, 5.0),
            word("c", 0.0, 0.0, -5.0, 5.0),
            word("d", 0.0, 0.0, 5.0, 0.0),
            word("\u{7}\u{0}", 0.0, 0.0, 5.0, 5.0),
            word("kept\t\u{0}", -20.0, -20.0, 30.0, 10.0),
        ];
        assert_eq!(layout(&broken, "de-DE"), lines("kept"));
    }

    #[test]
    fn small_text_is_enlarged_as_far_as_the_engine_allows() {
        assert_eq!(factor(800, 600, 1.0, 10_000), 2.0);
        assert!((factor(800, 600, 1.5, 10_000) - 4.0 / 3.0).abs() < 1e-9);
        assert_eq!(factor(800, 600, 2.0, 10_000), 1.0);
        assert_eq!(factor(800, 600, 3.0, 10_000), 1.0);
        assert_eq!(factor(8_000, 600, 1.0, 10_000), 1.25);
        assert_eq!(factor(600, 20_000, 2.0, 10_000), 0.5);
        let side = 5_000.0 * factor(5_000, 5_000, 1.0, 10_000);
        assert!(side * side <= 40_000_001.0, "{side}");
        for scale in [0.0, -1.0, f64::NAN] {
            assert_eq!(factor(0, 0, scale, 10_000), 2.0);
        }
    }
}
