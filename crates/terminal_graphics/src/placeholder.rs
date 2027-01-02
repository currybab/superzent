use alacritty_terminal::{
    term::cell::Cell,
    vte::ansi::{Color, Rgb},
};
use collections::HashMap;

/// The character that stands in for one cell of an image.
///
/// Its foreground color holds the image id, and combining characters hold the row and column of
/// the image that the cell shows.
pub const PLACEHOLDER: char = '\u{10eeee}';

/// A rectangle of cells that shows adjacent parts of one image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageFragment {
    pub image_id: u32,
    pub line: i32,
    pub column: i32,
    pub lines: u32,
    pub columns: u32,
    /// The cell of the image shown in the top left corner. This is not the image's own corner when
    /// it is partly scrolled out of view or covered.
    pub image_row: u32,
    pub image_column: u32,
}

/// Finds the images among cells given in reading order as `(line, column, cell)`.
pub fn image_fragments<'a>(
    cells: impl Iterator<Item = (i32, i32, &'a Cell)>,
) -> Vec<ImageFragment> {
    let mut fragments = Fragments::default();
    let mut current: Option<ImageFragment> = None;
    for (line, column, cell) in cells {
        let Some(next) = single_cell_fragment(line, column, cell) else {
            continue;
        };
        match &mut current {
            Some(current) if continues_line(current, &next) => current.columns += 1,
            _ => {
                if let Some(finished) = current.replace(next) {
                    fragments.push_line(finished);
                }
            }
        }
    }
    if let Some(finished) = current {
        fragments.push_line(finished);
    }
    fragments.fragments
}

fn single_cell_fragment(line: i32, column: i32, cell: &Cell) -> Option<ImageFragment> {
    if cell.c != PLACEHOLDER {
        return None;
    }
    let mut numbers = cell.zerowidth()?.iter().copied().map(diacritic_number);
    let image_row = numbers.next()??;
    let image_column = numbers.next()??;
    let id_high_byte = numbers.next().flatten().unwrap_or_default();
    let id_low_bytes = match cell.fg {
        Color::Spec(Rgb { r, g, b }) => u32::from_be_bytes([0, r, g, b]),
        Color::Indexed(index) => index.into(),
        Color::Named(_) => return None,
    };
    Some(ImageFragment {
        image_id: (id_high_byte << 24) | id_low_bytes,
        line,
        column,
        lines: 1,
        columns: 1,
        image_row,
        image_column,
    })
}

fn continues_line(fragment: &ImageFragment, next: &ImageFragment) -> bool {
    next.image_id == fragment.image_id
        && next.line == fragment.line
        && next.column == fragment.column + fragment.columns as i32
        && next.image_row == fragment.image_row
        && next.image_column == fragment.image_column + fragment.columns
}

#[derive(Default)]
struct Fragments {
    fragments: Vec<ImageFragment>,
    /// Indices of fragments by the line below them and their column. A search would be quadratic
    /// for a screen full of cells that cannot be merged.
    by_next_line: HashMap<(i32, i32), usize>,
}

impl Fragments {
    fn push_line(&mut self, line: ImageFragment) {
        let index_above = self.by_next_line.remove(&(line.line, line.column));
        let above = index_above
            .and_then(|index| Some((index, self.fragments.get_mut(index)?)))
            .filter(|(_, fragment)| {
                line.image_id == fragment.image_id
                    && line.columns == fragment.columns
                    && line.image_row == fragment.image_row + fragment.lines
                    && line.image_column == fragment.image_column
            });
        let index = match above {
            Some((index, fragment)) => {
                fragment.lines += 1;
                index
            }
            None => {
                self.fragments.push(line);
                self.fragments.len() - 1
            }
        };
        self.by_next_line
            .insert((line.line + 1, line.column), index);
    }
}

/// Removes placeholders from text taken out of the grid, where they would be unreadable.
pub fn strip_placeholders(text: String) -> String {
    if !text.contains(PLACEHOLDER) {
        return text;
    }
    let mut in_placeholder = false;
    text.chars()
        .filter(|character| {
            in_placeholder = *character == PLACEHOLDER
                || (in_placeholder && diacritic_number(*character).is_some());
            !in_placeholder
        })
        .collect()
}

fn diacritic_number(character: char) -> Option<u32> {
    DIACRITICS
        .binary_search(&character)
        .ok()
        .and_then(|index| index.try_into().ok())
}

/// The combining characters that stand for the numbers from 0, in order.
/// <https://sw.kovidgoyal.net/kitty/_downloads/f0a0de9ec8d9ff4456206db8e0814937/rowcolumn-diacritics.txt>
#[rustfmt::skip]
const DIACRITICS: [char; 297] = [
    '\u{305}', '\u{30d}', '\u{30e}', '\u{310}', '\u{312}', '\u{33d}', '\u{33e}', '\u{33f}',
    '\u{346}', '\u{34a}', '\u{34b}', '\u{34c}', '\u{350}', '\u{351}', '\u{352}', '\u{357}',
    '\u{35b}', '\u{363}', '\u{364}', '\u{365}', '\u{366}', '\u{367}', '\u{368}', '\u{369}',
    '\u{36a}', '\u{36b}', '\u{36c}', '\u{36d}', '\u{36e}', '\u{36f}', '\u{483}', '\u{484}',
    '\u{485}', '\u{486}', '\u{487}', '\u{592}', '\u{593}', '\u{594}', '\u{595}', '\u{597}',
    '\u{598}', '\u{599}', '\u{59c}', '\u{59d}', '\u{59e}', '\u{59f}', '\u{5a0}', '\u{5a1}',
    '\u{5a8}', '\u{5a9}', '\u{5ab}', '\u{5ac}', '\u{5af}', '\u{5c4}', '\u{610}', '\u{611}',
    '\u{612}', '\u{613}', '\u{614}', '\u{615}', '\u{616}', '\u{617}', '\u{657}', '\u{658}',
    '\u{659}', '\u{65a}', '\u{65b}', '\u{65d}', '\u{65e}', '\u{6d6}', '\u{6d7}', '\u{6d8}',
    '\u{6d9}', '\u{6da}', '\u{6db}', '\u{6dc}', '\u{6df}', '\u{6e0}', '\u{6e1}', '\u{6e2}',
    '\u{6e4}', '\u{6e7}', '\u{6e8}', '\u{6eb}', '\u{6ec}', '\u{730}', '\u{732}', '\u{733}',
    '\u{735}', '\u{736}', '\u{73a}', '\u{73d}', '\u{73f}', '\u{740}', '\u{741}', '\u{743}',
    '\u{745}', '\u{747}', '\u{749}', '\u{74a}', '\u{7eb}', '\u{7ec}', '\u{7ed}', '\u{7ee}',
    '\u{7ef}', '\u{7f0}', '\u{7f1}', '\u{7f3}', '\u{816}', '\u{817}', '\u{818}', '\u{819}',
    '\u{81b}', '\u{81c}', '\u{81d}', '\u{81e}', '\u{81f}', '\u{820}', '\u{821}', '\u{822}',
    '\u{823}', '\u{825}', '\u{826}', '\u{827}', '\u{829}', '\u{82a}', '\u{82b}', '\u{82c}',
    '\u{82d}', '\u{951}', '\u{953}', '\u{954}', '\u{f82}', '\u{f83}', '\u{f86}', '\u{f87}',
    '\u{135d}', '\u{135e}', '\u{135f}', '\u{17dd}', '\u{193a}', '\u{1a17}', '\u{1a75}', '\u{1a76}',
    '\u{1a77}', '\u{1a78}', '\u{1a79}', '\u{1a7a}', '\u{1a7b}', '\u{1a7c}', '\u{1b6b}', '\u{1b6d}',
    '\u{1b6e}', '\u{1b6f}', '\u{1b70}', '\u{1b71}', '\u{1b72}', '\u{1b73}', '\u{1cd0}', '\u{1cd1}',
    '\u{1cd2}', '\u{1cda}', '\u{1cdb}', '\u{1ce0}', '\u{1dc0}', '\u{1dc1}', '\u{1dc3}', '\u{1dc4}',
    '\u{1dc5}', '\u{1dc6}', '\u{1dc7}', '\u{1dc8}', '\u{1dc9}', '\u{1dcb}', '\u{1dcc}', '\u{1dd1}',
    '\u{1dd2}', '\u{1dd3}', '\u{1dd4}', '\u{1dd5}', '\u{1dd6}', '\u{1dd7}', '\u{1dd8}', '\u{1dd9}',
    '\u{1dda}', '\u{1ddb}', '\u{1ddc}', '\u{1ddd}', '\u{1dde}', '\u{1ddf}', '\u{1de0}', '\u{1de1}',
    '\u{1de2}', '\u{1de3}', '\u{1de4}', '\u{1de5}', '\u{1de6}', '\u{1dfe}', '\u{20d0}', '\u{20d1}',
    '\u{20d4}', '\u{20d5}', '\u{20d6}', '\u{20d7}', '\u{20db}', '\u{20dc}', '\u{20e1}', '\u{20e7}',
    '\u{20e9}', '\u{20f0}', '\u{2cef}', '\u{2cf0}', '\u{2cf1}', '\u{2de0}', '\u{2de1}', '\u{2de2}',
    '\u{2de3}', '\u{2de4}', '\u{2de5}', '\u{2de6}', '\u{2de7}', '\u{2de8}', '\u{2de9}', '\u{2dea}',
    '\u{2deb}', '\u{2dec}', '\u{2ded}', '\u{2dee}', '\u{2def}', '\u{2df0}', '\u{2df1}', '\u{2df2}',
    '\u{2df3}', '\u{2df4}', '\u{2df5}', '\u{2df6}', '\u{2df7}', '\u{2df8}', '\u{2df9}', '\u{2dfa}',
    '\u{2dfb}', '\u{2dfc}', '\u{2dfd}', '\u{2dfe}', '\u{2dff}', '\u{a66f}', '\u{a67c}', '\u{a67d}',
    '\u{a6f0}', '\u{a6f1}', '\u{a8e0}', '\u{a8e1}', '\u{a8e2}', '\u{a8e3}', '\u{a8e4}', '\u{a8e5}',
    '\u{a8e6}', '\u{a8e7}', '\u{a8e8}', '\u{a8e9}', '\u{a8ea}', '\u{a8eb}', '\u{a8ec}', '\u{a8ed}',
    '\u{a8ee}', '\u{a8ef}', '\u{a8f0}', '\u{a8f1}', '\u{aab0}', '\u{aab2}', '\u{aab3}', '\u{aab7}',
    '\u{aab8}', '\u{aabe}', '\u{aabf}', '\u{aac1}', '\u{fe20}', '\u{fe21}', '\u{fe22}', '\u{fe23}',
    '\u{fe24}', '\u{fe25}', '\u{fe26}', '\u{10a0f}', '\u{10a38}', '\u{1d185}', '\u{1d186}', '\u{1d187}',
    '\u{1d188}', '\u{1d189}', '\u{1d1aa}', '\u{1d1ab}', '\u{1d1ac}', '\u{1d1ad}', '\u{1d242}', '\u{1d243}',
    '\u{1d244}',
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ImageStore, Placement, channel, scanner::Scanner};
    use alacritty_terminal::{
        Term, event::VoidListener, grid::Dimensions, term::Config, vte::ansi::Processor,
    };
    use futures::executor::block_on;

    struct Screen;

    impl Dimensions for Screen {
        fn total_lines(&self) -> usize {
            50
        }

        fn screen_lines(&self) -> usize {
            50
        }

        fn columns(&self) -> usize {
            120
        }
    }

    fn print(output: &[u8]) -> Term<VoidListener> {
        let mut term = Term::new(Config::default(), &Screen, VoidListener);
        Processor::<alacritty_terminal::vte::ansi::StdSyncHandler>::new()
            .advance(&mut term, output);
        term
    }

    fn fragments(term: &Term<VoidListener>) -> Vec<ImageFragment> {
        image_fragments(
            term.grid()
                .display_iter()
                .map(|cell| (cell.point.line.0, cell.point.column.0 as i32, cell.cell)),
        )
    }

    fn placeholders(row: usize, columns: std::ops::Range<usize>) -> String {
        columns
            .map(|column| format!("{PLACEHOLDER}{}{}", DIACRITICS[row], DIACRITICS[column]))
            .collect()
    }

    /// Recorded from Claude Code 2.1.358 reading a PNG. This is the test to watch when updating
    /// `alacritty_terminal`: nothing but the grid's own behavior keeps placeholders intact.
    #[test]
    fn replays_a_recorded_claude_code_thumbnail() {
        let output = include_bytes!("../fixtures/claude_code_2_1_358_thumbnail.bin");

        let (sink, receiver) = channel();
        Scanner::default().scan(output, &mut |command| sink.send(command));
        drop(sink);
        let store = ImageStore::default();
        block_on(store.process(receiver, || {}));

        assert_eq!(
            fragments(&print(output)),
            [ImageFragment {
                image_id: 15014207,
                line: 10,
                column: 3,
                lines: 8,
                columns: 16,
                image_row: 0,
                image_column: 0,
            }]
        );
        let stored = store.get(15014207).expect("image was stored");
        assert_eq!(
            stored.placement,
            Placement {
                columns: 16,
                rows: 8
            }
        );
        let size = stored.image.size(0);
        assert_eq!((size.width.0, size.height.0), (160, 160));
    }

    #[test]
    fn separates_images_and_covered_parts() {
        let output = format!(
            "\x1b[38;2;0;0;1m{}\x1b[38;2;0;0;2m{}\r\n\x1b[38;2;0;0;1m{}XX",
            placeholders(3, 1..4),
            placeholders(0, 0..2),
            placeholders(4, 1..2),
        );
        let fragment = |image_id, line, column, columns, image_row, image_column| ImageFragment {
            image_id,
            line,
            column,
            lines: 1,
            columns,
            image_row,
            image_column,
        };
        assert_eq!(
            fragments(&print(output.as_bytes())),
            [
                fragment(1, 0, 0, 3, 3, 1),
                fragment(2, 0, 3, 2, 0, 0),
                fragment(1, 1, 0, 1, 4, 1),
            ]
        );
    }

    #[test]
    fn strips_placeholders_but_keeps_other_combining_characters() {
        let text = format!("e\u{305}a{}b\u{305}", placeholders(2, 0..3));
        assert_eq!(strip_placeholders(text), "e\u{305}ab\u{305}");
    }
}
