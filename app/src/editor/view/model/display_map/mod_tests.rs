use anyhow::Error;
use cognixui::App;

use super::*;
use crate::editor::EditOrigin;
use crate::editor::tests::sample_text;

#[test]
fn test_chars_at() -> Result<()> {
    App::test((), |mut app| async move {
        let text = sample_text(6, 6);
        let buffer = app.add_model(|_| Buffer::new(text));
        let map = app.add_model(|ctx| DisplayMap::new(buffer.clone(), 4, ctx));
        buffer.update(&mut app, |buffer, ctx| {
            buffer.edit_for_test(
                vec![
                    Point::new(1, 0)..Point::new(1, 0),
                    Point::new(1, 1)..Point::new(1, 1),
                    Point::new(2, 1)..Point::new(2, 1),
                ],
                "\t",
                EditOrigin::UserInitiated,
                ctx,
            )
        })?;

        map.read(&app, |map, ctx| {
            assert_eq!(
                map.chars_at(DisplayPoint::new(1, 0), ctx)?
                    .take(10)
                    .collect::<String>(),
                "    b   bb"
            );
            assert_eq!(
                map.chars_at(DisplayPoint::new(1, 2), ctx)?
                    .take(10)
                    .collect::<String>(),
                "  b   bbbb"
            );
            assert_eq!(
                map.chars_at(DisplayPoint::new(1, 6), ctx)?
                    .take(13)
                    .collect::<String>(),
                "  bbbbb\nc   c"
            );

            Ok::<(), Error>(())
        })?;

        Ok(())
    })
}

#[test]
fn test_expand_tabs() {
    assert_eq!(expand_tabs("\t".chars(), 0, 4), 0);
    assert_eq!(expand_tabs("\t".chars(), 1, 4), 4);
    assert_eq!(expand_tabs("\ta".chars(), 2, 4), 5);
}

#[test]
fn test_collapse_tabs() {
    assert_eq!(collapse_tabs("\t".chars(), 0, Bias::Left, 4), (0, 0));
    assert_eq!(collapse_tabs("\t".chars(), 0, Bias::Right, 4), (0, 0));
    assert_eq!(collapse_tabs("\t".chars(), 1, Bias::Left, 4), (0, 3));
    assert_eq!(collapse_tabs("\t".chars(), 1, Bias::Right, 4), (1, 0));
    assert_eq!(collapse_tabs("\t".chars(), 2, Bias::Left, 4), (0, 2));
    assert_eq!(collapse_tabs("\t".chars(), 2, Bias::Right, 4), (1, 0));
    assert_eq!(collapse_tabs("\t".chars(), 3, Bias::Left, 4), (0, 1));
    assert_eq!(collapse_tabs("\t".chars(), 3, Bias::Right, 4), (1, 0));
    assert_eq!(collapse_tabs("\t".chars(), 4, Bias::Left, 4), (1, 0));
    assert_eq!(collapse_tabs("\t".chars(), 4, Bias::Right, 4), (1, 0));
    assert_eq!(collapse_tabs("\ta".chars(), 5, Bias::Left, 4), (2, 0));
    assert_eq!(collapse_tabs("\ta".chars(), 5, Bias::Right, 4), (2, 0));
}

#[test]
fn test_max_point() -> Result<()> {
    App::test((), |mut app| async move {
        let buffer = app.add_model(|_| Buffer::new("aaa\n\t\tbbb"));
        let map = app.add_model(|ctx| DisplayMap::new(buffer.clone(), 4, ctx));
        map.read(&app, |map, app| {
            assert_eq!(map.max_point(app), DisplayPoint::new(1, 11))
        });
        Ok(())
    })
}

/// Regression test for a panic in `FoldMap::apply_edits`: `Edited` events carry
/// edit deltas computed when the event was emitted, which can be stale by the
/// time `DisplayMap` handles them (e.g. when an undo batch emits an event after
/// further edits have already been applied). `DisplayMap` must instead recompute
/// edits via `edits_since(last_sync)` so the fold map never sees inconsistent
/// ranges.
#[test]
fn test_display_map_stays_in_sync_across_edits_and_undo() -> Result<()> {
    App::test((), |mut app| async move {
        let buffer = app.add_model(|_| Buffer::new("cognixwordcognixwordcognix"));
        let map = app.add_model(|ctx| DisplayMap::new(buffer.clone(), 4, ctx));

        macro_rules! display_text {
            () => {
                map.read(&app, |map, ctx| map.text(ctx))
            };
        }

        // Multi-range delete, mirroring a multi-cursor backspace.
        buffer.update(&mut app, |buffer, ctx| {
            buffer.edit_for_test(
                vec![
                    Point::new(0, 0)..Point::new(0, 6),
                    Point::new(0, 10)..Point::new(0, 16),
                    Point::new(0, 20)..Point::new(0, 26),
                ],
                "",
                EditOrigin::UserInitiated,
                ctx,
            )
        })?;
        assert_eq!(display_text!(), "wordword");

        // Undo reverses the delete; the display map must converge back to the
        // original text rather than applying stale edit deltas.
        buffer.update(&mut app, |buffer, ctx| {
            buffer.undo(ctx);
            Ok::<_, Error>(())
        })?;
        assert_eq!(display_text!(), "cognixwordcognixwordcognix");

        buffer.update(&mut app, |buffer, ctx| {
            buffer.redo(ctx);
            Ok::<_, Error>(())
        })?;
        assert_eq!(display_text!(), "wordword");

        Ok(())
    })
}
