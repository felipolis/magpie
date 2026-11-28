//! Putting recognized pieces of text back in reading order: top to bottom,
//! and left to right within a line.

use super::detect::TextBox;

/// Joins pieces of text into lines, in reading order.
pub(crate) fn reading_order(mut pieces: Vec<(TextBox, String)>) -> String {
    pieces.sort_by_key(|(text_box, _)| (text_box.top, text_box.left));
    let mut lines: Vec<Vec<(TextBox, String)>> = Vec::new();
    for piece in pieces {
        match lines
            .iter_mut()
            .find(|line| line.iter().any(|(other, _)| same_line(&piece.0, other)))
        {
            Some(line) => line.push(piece),
            None => lines.push(vec![piece]),
        }
    }
    lines
        .into_iter()
        .map(|mut line| {
            line.sort_by_key(|(text_box, _)| text_box.left);
            line.into_iter()
                .map(|(_, text)| text)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Two boxes are on one line when they share at least half the shorter
/// one's height.
fn same_line(first: &TextBox, second: &TextBox) -> bool {
    let overlap = first
        .bottom
        .min(second.bottom)
        .saturating_sub(first.top.max(second.top));
    let shorter = first.height().min(second.height()).max(1);
    overlap * 2 >= shorter
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(left: u32, top: u32, text: &str) -> (TextBox, String) {
        (
            TextBox {
                left,
                top,
                right: left + 50,
                bottom: top + 20,
            },
            text.to_owned(),
        )
    }

    #[test]
    fn pieces_read_top_to_bottom_and_left_to_right() {
        let pieces = vec![
            piece(200, 52, "R$ 120,00"),
            piece(10, 50, "Total:"),
            piece(10, 10, "Recibo"),
        ];

        assert_eq!(reading_order(pieces), "Recibo\nTotal: R$ 120,00");
    }
}
