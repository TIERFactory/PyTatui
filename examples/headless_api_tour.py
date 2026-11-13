"""Headless tour of the pytatui API — runs on any OS with no TTY required.

This example exercises the parts of the library that do not need a real
terminal: layout math, styling, buffers/diffs, widgets, symbols, palettes,
events, commands, prompts and the in-memory ``TestBackend``.  It is a good
smoke test / API reference for agents writing code against pytatui.

Usage::

    python examples/headless_api_tour.py
"""

from __future__ import annotations

import pytatui as rt

checks = 0


def check(condition: bool, message: str) -> None:
    global checks
    assert condition, message
    checks += 1


def section(title: str) -> None:
    print(f"\n== {title} ==")


def main() -> None:
    section("versions")
    check(rt.__version__ == "1.0.0", "package version")
    check(rt.__ratatui_version__ == "0.30.2", "ratatui version")
    print(f"pytatui {rt.__version__} on ratatui {rt.__ratatui_version__}")

    section("layout")
    area = rt.Rect(0, 0, 60, 20)
    columns = rt.Layout.horizontal(
        [rt.Constraint.percentage(30), rt.Constraint.min(20), rt.Constraint.fill(1)]
    ).split(area)
    check(len(columns) == 3, "three layout columns")
    check(sum(c.width for c in columns) == 60, "columns fill the area")
    check(columns[0].width == 18, "30% of 60 is 18")
    padded = rt.Layout().constraints([rt.Constraint.length(10)]).spacing(2).margin(1)
    check(len(padded.split(area)) == 1, "layout with margin/spacing splits")

    section("text & styling")
    title_style = rt.Style().fg(rt.Color.cyan()).bold()
    span = rt.Span("bold text", rt.Style().add_modifier(rt.Modifier.bold()))
    line = rt.Line([span, rt.Span(" plain")]).style(title_style)
    text = rt.Text([line]).centered()
    paragraph = (
        rt.Paragraph(text)
        .block(rt.Block().bordered().title("Demo").border_type(rt.BorderType.Rounded))
        .wrap(wrap=True)
    )
    check(paragraph is not None, "paragraph builder")
    check(rt.Color.from_hsl(120, 1.0, 0.5) == rt.Color.rgb(0, 255, 0), "HSL green")
    check(rt.Color.from_str("#ff0000") == rt.Color.rgb(255, 0, 0), "parse hex colour")

    section("buffer & diffing")
    prev = rt.Buffer(rt.Rect(0, 0, 10, 3))
    prev.set_string(1, 1, "hi", rt.Style().bold())
    check(prev.get_string(1, 1, 2) == "hi", "buffer string round-trip")
    cell = prev.cell(1, 1)
    check(cell is not None and cell.symbol == "h", "buffer cell snapshot")
    nxt = rt.Buffer(rt.Rect(0, 0, 10, 3))
    nxt.set_string(1, 1, "ho", rt.Style().bold())
    changes = prev.diff(nxt).changed_cells()
    check(len(changes) == 1, "one changed cell")

    section("symbols & palettes")
    check(rt.BORDER_PLAIN.top_left == "┌", "box-drawing border symbols")
    check(rt.BAR_FULL == "█", "bar symbol")
    check(rt.TAILWIND_SLATE.c500 == rt.Color.rgb(0x64, 0x74, 0x8B), "tailwind palette value")
    bars = rt.BarSet(full="=", empty="-")
    check(bars.full == "=", "custom symbol set")

    section("widgets (construction)")
    widgets = [
        rt.Gauge().percent(42).label("42%"),
        rt.LineGauge().ratio(0.5),
        rt.Tabs(["one", "two"]).select(1),
        rt.Sparkline().data([1, 3, 2, 5]),
        rt.List([rt.ListItem("first"), rt.ListItem("second")]).highlight_symbol("> "),
        rt.Table(
            [rt.Row([rt.Cell("a"), rt.Cell("b")])],
            column_widths=[rt.Constraint.length(5), rt.Constraint.length(5)],
            header=rt.Row.from_strings(["A", "B"]),
        ),
        rt.Scrollbar(rt.ScrollbarOrientation.VerticalRight),
        rt.Block().borders(top=True, bottom=True),
        rt.BorderType.Thick,
        rt.Fill().symbol("."),
        rt.RatatuiLogo.tiny(),
        rt.RatatuiMascot(),
        rt.Clear(),
        rt.Padding.uniform(1),
        rt.Shadow.overlay(),
    ]
    check(all(w is not None for w in widgets), "widget construction")

    section("chart, canvas & calendar")
    chart = (
        rt.Chart(
            [
                rt.Dataset([(0.0, 0.0), (1.0, 2.0), (2.0, 1.0)])
                .name("series")
                .graph_type(rt.GraphType.Line)
                .marker(rt.Marker.Braille)
            ]
        )
        .x_axis(rt.Axis().bounds(0.0, 2.0).labels(["0", "1", "2"]))
        .y_axis(rt.Axis().bounds(0.0, 2.0))
        .legend_position(rt.LegendPosition.Bottom)
    )
    canvas = rt.Canvas(20, 10)
    canvas.draw_line(0.0, 0.0, 10.0, 10.0)
    canvas.draw_point(3.0, 4.0)
    check(canvas.len == 2, "canvas shapes recorded")
    date = rt.CalendarDate.from_ymd(2026, 11, 13)
    events = rt.CalendarEventStore.today_highlighted(rt.Style().fg(rt.Color.red()))
    monthly = rt.Monthly(date, events).show_month_header(rt.Style().bold())
    check((monthly.width(), monthly.height()) != (0, 0), "calendar widget size")
    check(chart is not None and canvas is not None, "chart/canvas builder")

    section("events (offline construction)")
    key = rt.Event.key(rt.KeyCode.char("q"), rt.KeyModifiers.control())
    check(key.is_key_press(), "key press helper")
    key_event = key.as_key_event()
    check(key_event.code == "q" and key_event.ctrl, "key event accessors")
    check(rt.KeyCode.enter().label == "Enter", "platform-independent key labels")
    mouse = rt.MouseEvent(rt.MouseEventKind.down(rt.MouseButton.Left), 3, 4)
    mouse_event = rt.Event.mouse(mouse).as_mouse_event()
    check(mouse_event is not None and mouse_event.column == 3, "mouse event")
    check(rt.Event.paste("clip").as_paste_event() == "clip", "paste event")
    resized = rt.Event.resize(80, 24).as_resize_event()
    check(resized == (80, 24), "resize event")
    check(rt.KeyModifiers.shift().contains(rt.KeyModifiers.shift()), "modifier flags")

    section("terminal commands (construction only)")
    commands = [
        rt.MoveTo(2, 3),
        rt.SetTitle("title"),
        rt.SetSize(80, 24),
        rt.EnterAlternateScreen(),
        rt.ClearTerminal(rt.TerminalClearType.All),
        rt.SetForegroundColor(rt.AnsiColor.red()),
        rt.CopyToClipboard("text"),
    ]
    check(all(repr(c) for c in commands), "command reprs")

    section("prompts")
    state = rt.TextState("hello")
    state.handle_key(rt.KeyEvent(rt.KeyCode.char("!")))
    check("!" in state.value(), "text state key handling")
    prompt = rt.TextPrompt("Name: ")
    check(prompt is not None, "text prompt")

    section("TestBackend (in-memory)")
    backend = rt.TestBackend.with_lines(["hello", "world"])
    check(backend.to_string().splitlines()[:2] == ["hello", "world"], "backend lines")
    backend.assert_buffer_lines(["hello", "world"])
    backend.resize(20, 5)
    check(backend.buffer.area.width == 20, "backend resize")
    check(rt.is_tty() in (True, False), "tty detection")

    section("errors")
    try:
        rt.Color.from_str("definitely-not-a-colour")
    except rt.ParseColorError:
        check(True, "parse errors raise ParseColorError")
    else:  # pragma: no cover
        raise AssertionError("expected ParseColorError")
    check(issubclass(rt.ParseColorError, rt.PytatuiError), "error hierarchy")

    print(f"\nOK — {checks} headless checks passed")


if __name__ == "__main__":
    main()
