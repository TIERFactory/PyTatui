import io

import pytest
from pytatui import (
    AnsiColor,
    Colored,
    CopyToClipboard,
    EnableMouseCapture,
    Event,
    KeyboardEnhancementFlags,
    KeyCode,
    KeyEvent,
    KeyEventKind,
    KeyEventState,
    KeyModifiers,
    MoveTo,
    MoveUp,
    Print,
    PushKeyboardEnhancementFlags,
    TextAttribute,
    command_ansi,
    execute,
    queue,
    style,
)


def test_commands_can_be_written_to_text_and_binary_streams():
    text = io.StringIO()
    queue(text, MoveTo(3, 4), Print("hello"))
    assert text.getvalue() == "\x1b[5;4Hhello"
    assert MoveTo(3, 4).x == 3
    assert MoveUp(2).count == 2

    binary = io.BytesIO()
    execute(binary, MoveTo(3, 4), Print("hello"), binary=True)
    assert binary.getvalue() == b"\x1b[5;4Hhello"
    assert "\x1b[" in command_ansi(EnableMouseCapture())
    with pytest.raises(TypeError):
        command_ansi(object())


def test_command_writer_handles_partial_unicode_writes():
    class PartialWriter:
        def __init__(self):
            self.text = ""

        def write(self, text):
            self.text += text[:1]
            return min(1, len(text))

    writer = PartialWriter()
    queue(writer, Print("界x"))
    assert writer.text == "界x"


def test_ansi_color_and_attributes_are_inspectable():
    assert AnsiColor.parse_ansi("5;26") == AnsiColor.indexed(26)
    assert AnsiColor.parse_ansi("bad") is None
    color = Colored.parse_ansi("48;2;1;2;3")
    assert color.kind == "background"
    assert color.color == AnsiColor.rgb(1, 2, 3)
    assert TextAttribute.Bold in TextAttribute.iterator()
    assert TextAttribute.Bold.bytes() != 0

    text = style("hello").with_color(AnsiColor.red()).attribute(TextAttribute.Bold)
    assert text.style.foreground_color == AnsiColor.red()
    assert text.style.attributes.has(TextAttribute.Bold)
    assert "hello" in str(text)


def test_clipboard_can_encode_binary_content():
    command = CopyToClipboard.from_bytes(b"\x00\xff")
    assert command.content_bytes == b"\x00\xff"
    assert command_ansi(command) == "\x1b]52;c;AP8=\x1b\\"
    with pytest.raises(ValueError):
        _ = command.content


def test_input_flags_and_key_event_round_trip():
    control = KeyModifiers.control()
    shift = KeyModifiers.shift()
    assert ((control | shift) - control) == shift
    assert (~control).contains(shift)
    assert KeyModifiers.from_bits(control.bits()) == control
    assert KeyEventState.from_bits(KeyEventState.caps_lock().bits()) == KeyEventState.caps_lock()

    flags = KeyboardEnhancementFlags.report_event_types()
    assert KeyboardEnhancementFlags.from_bits(flags.bits()) == flags
    assert flags.intersects(flags)
    assert PushKeyboardEnhancementFlags(flags).flags == flags

    key = KeyEvent.new_with_kind_and_state(
        KeyCode.char("x"), control, KeyEventKind.Release, KeyEventState.caps_lock()
    )
    wrapped = Event.from_key_event(key)
    assert wrapped.is_key_release()
    assert wrapped.as_key_event().modifiers == control
    assert wrapped.as_key_event().state == KeyEventState.caps_lock()
