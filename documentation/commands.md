# Terminal commands and ANSI

[Index](README.md) · [Behavior and limits](behavior.md)

## Module functions

- `flush() -> None` — Flush commands previously queued with `.queue()`.
- `supports_ansi() -> bool` — Whether the current terminal supports ANSI escape sequences.
- `available_color_count() -> int` — Number of colours the current terminal advertises.
- `force_color_output(enabled: bool) -> None` — Force coloured output on (`True`) or off (`False`), overriding `NO_COLOR`.
- `style(content: str) -> StyledContent` — Wrap `content` in an empty `StyledContent` (crossterm's `style` helper).
- `command_ansi(command: object) -> str` — Return the ANSI text emitted by a Crossterm command.
- `queue(writer: object, *commands: object, binary: bool=False) -> None` — Write commands to a Python text writer without flushing. Set `binary=True` for a binary writer. ANSI output requires terminal support.
- `execute(writer: object, *commands: object, binary: bool=False) -> None` — Write commands to a Python writer and flush it.

## `PushKeyboardEnhancementFlags`

Command pushing keyboard-protocol enhancement flags.

- `PushKeyboardEnhancementFlags(flags: KeyboardEnhancementFlags)` — constructor
- `flags: KeyboardEnhancementFlags` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `PopKeyboardEnhancementFlags`

Command popping one level of keyboard enhancement flags.

- `PopKeyboardEnhancementFlags()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EnableMouseCapture`

Command enabling mouse event capture.

- `EnableMouseCapture()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `DisableMouseCapture`

Command disabling mouse event capture.

- `DisableMouseCapture()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EnableBracketedPaste`

Command enabling bracketed-paste mode.

- `EnableBracketedPaste()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `DisableBracketedPaste`

Command disabling bracketed-paste mode.

- `DisableBracketedPaste()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EnableFocusChange`

Command enabling focus gained/lost events.

- `EnableFocusChange()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `DisableFocusChange`

Command disabling focus gained/lost events.

- `DisableFocusChange()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveTo`

Move the cursor to `(x, y)`; `(0, 0)` is the top-left cell.

- `MoveTo(x: int, y: int)` — constructor
- `x: int` — read-only property.
- `y: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveToColumn`

Move the cursor to the given column on the current row (0-based).

- `MoveToColumn(column: int)` — constructor
- `column: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveToRow`

Move the cursor to the given row on the current column (0-based).

- `MoveToRow(row: int)` — constructor
- `row: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveToNextLine`

Move the cursor `count` lines down and to the first column (1-based).

- `MoveToNextLine(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveToPreviousLine`

Move the cursor `count` lines up and to the first column (1-based).

- `MoveToPreviousLine(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveUp`

Move the cursor up by `count` cells (1-based).

- `MoveUp(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveDown`

Move the cursor down by `count` cells (1-based).

- `MoveDown(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveLeft`

Move the cursor left by `count` cells (1-based).

- `MoveLeft(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `MoveRight`

Move the cursor right by `count` cells (1-based).

- `MoveRight(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SavePosition`

Save the current cursor position.

- `SavePosition()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `RestorePosition`

Restore the cursor position saved with `SavePosition`.

- `RestorePosition()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `Hide`

Hide the cursor.

- `Hide()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `Show`

Show the cursor.

- `Show()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EnableBlinking`

Enable cursor blinking.

- `EnableBlinking()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `DisableBlinking`

Disable cursor blinking.

- `DisableBlinking()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetCursorStyle`

The shape of the terminal cursor (crossterm `SetCursorStyle`).

- `DefaultUserShape: SetCursorStyle` — class attribute.
- `BlinkingBlock: SetCursorStyle` — class attribute.
- `SteadyBlock: SetCursorStyle` — class attribute.
- `BlinkingUnderScore: SetCursorStyle` — class attribute.
- `SteadyUnderScore: SetCursorStyle` — class attribute.
- `BlinkingBar: SetCursorStyle` — class attribute.
- `SteadyBar: SetCursorStyle` — class attribute.
- `SetCursorStyle()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `ClearTerminal`

Clear part of the terminal.

- `ClearTerminal(clear_type: ClearType)` — constructor
- `clear_type: ClearType` — read-only property. The part of the terminal this command clears.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `ClearType`

The part of the terminal buffer that `ClearTerminal` erases.

- `All: ClearType` — class attribute.
- `Purge: ClearType` — class attribute.
- `FromCursorDown: ClearType` — class attribute.
- `FromCursorUp: ClearType` — class attribute.
- `CurrentLine: ClearType` — class attribute.
- `UntilNewLine: ClearType` — class attribute.

## `TerminalClearType`

Alias of `ClearType`.

## `ScrollUp`

Scroll the terminal up by `count` lines.

- `ScrollUp(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `ScrollDown`

Scroll the terminal down by `count` lines.

- `ScrollDown(count: int)` — constructor
- `count: int` — read-only property.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetTitle`

Set the terminal window title.

- `SetTitle(title: str)` — constructor
- `title: str` — read-only property. The title this command sets.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetSize`

Resize the terminal buffer to `columns` x `rows`.

- `SetSize(columns: int, rows: int)` — constructor
- `columns: int` — read-only property. The requested column count.
- `rows: int` — read-only property. The requested row count.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EnterAlternateScreen`

Switch to the alternate screen buffer.

- `EnterAlternateScreen()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `LeaveAlternateScreen`

Switch back to the main screen buffer.

- `LeaveAlternateScreen()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EnableLineWrap`

Enable terminal line wrapping.

- `EnableLineWrap()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `DisableLineWrap`

Disable terminal line wrapping.

- `DisableLineWrap()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `BeginSynchronizedUpdate`

Begin a synchronized terminal update (no tearing).

- `BeginSynchronizedUpdate()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `EndSynchronizedUpdate`

End a synchronized terminal update.

- `EndSynchronizedUpdate()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `CopyToClipboard`

Copy content to the terminal host clipboard with OSC 52.

- `CopyToClipboard(content: str, destination: ClipboardSelection | None=None)` — constructor
- `to_clipboard_from(content: str) -> CopyToClipboard` — static; Create a copy command that writes to the default clipboard.
- `to_primary_from(content: str) -> CopyToClipboard` — static; Create a copy command that writes to the primary selection.
- `from_bytes(content: bytes, destination: ClipboardSelection | None=None) -> CopyToClipboard` — static; Create a clipboard command from arbitrary bytes.
- `content: str` — read-only property. The copied content as UTF-8 text, when it is valid UTF-8.
- `content_bytes: bytes` — read-only property. The original bytes copied by this command.
- `destination: ClipboardSelection` — read-only property. The clipboard destinations.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `ClipboardSelection`

An ordered list of clipboard destinations for a copy.

- `ClipboardSelection(types: list[ClipboardType] | None=None)` — constructor
- `parse(text: str) -> ClipboardSelection` — static; Parse a selection from its OSC 52 "Pc" string (e.g. `"cp"`).
- `types: list[ClipboardType]` — read-only property. The ordered clipboard destinations.
- `__str__() -> str` — Return str(self).

## `ClipboardType`

A clipboard destination for `CopyToClipboard` (OSC 52 "Pc" value).

- `Clipboard: ClipboardType` — class attribute.
- `Primary: ClipboardType` — class attribute.
- `ClipboardType(value: str)` — constructor
- `other(value: str) -> ClipboardType` — static; Any other clipboard type, from its OSC 52 character.
- `osc52_char() -> str` — The OSC 52 character for this clipboard type.

## `AnsiColor`

A crossterm ANSI colour.

- `AnsiColor(value: object)` — constructor
- `from_name(name: str) -> AnsiColor` — static; Create a colour from its name (case-insensitive, e.g. `"dark_red"`).
- `parse_ansi(text: str) -> AnsiColor | None` — static; Parse a Crossterm ANSI colour payload such as `5;26` or `2;1;2;3`.
- `reset() -> AnsiColor` — static; The terminal default colour.
- `black() -> AnsiColor` — static; Black.
- `dark_grey() -> AnsiColor` — static; Dark grey.
- `red() -> AnsiColor` — static; Light red.
- `dark_red() -> AnsiColor` — static; Dark red.
- `green() -> AnsiColor` — static; Light green.
- `dark_green() -> AnsiColor` — static; Dark green.
- `yellow() -> AnsiColor` — static; Light yellow.
- `dark_yellow() -> AnsiColor` — static; Dark yellow.
- `blue() -> AnsiColor` — static; Light blue.
- `dark_blue() -> AnsiColor` — static; Dark blue.
- `magenta() -> AnsiColor` — static; Light magenta.
- `dark_magenta() -> AnsiColor` — static; Dark magenta.
- `cyan() -> AnsiColor` — static; Light cyan.
- `dark_cyan() -> AnsiColor` — static; Dark cyan.
- `white() -> AnsiColor` — static; White.
- `grey() -> AnsiColor` — static; Grey.
- `rgb(r: int, g: int, b: int) -> AnsiColor` — static; A true-colour RGB value.
- `ansi_value(index: int) -> AnsiColor` — static; A 256-colour palette entry.
- `indexed(index: int) -> AnsiColor` — static; A 256-colour palette entry (alias of `ansi_value`).

## `AnsiColors`

Optional foreground/background colours (crossterm `Colors`).

- `AnsiColors(foreground: AnsiColor | None=None, background: AnsiColor | None=None)` — constructor
- `empty() -> AnsiColors` — static; Create a colour pair with neither colour set.
- `foreground: AnsiColor | None` — read-only property. The foreground colour, or `None`.
- `background: AnsiColor | None` — read-only property. The background colour, or `None`.
- `then(other: AnsiColors) -> AnsiColors` — Apply this pair and then `other`, with `other` taking precedence.

## `AnsiContentStyle`

Colours and attributes applied to content (crossterm `ContentStyle`).

- `AnsiContentStyle()` — constructor
- `fg(color: AnsiColor) -> AnsiContentStyle` — Return a copy with the foreground colour set.
- `bg(color: AnsiColor) -> AnsiContentStyle` — Return a copy with the background colour set.
- `underline(color: AnsiColor) -> AnsiContentStyle` — Return a copy with the underline colour set.
- `set_attribute(attribute: TextAttribute) -> AnsiContentStyle` — Return a copy with one more attribute set.
- `set_attributes(attributes: Attributes) -> AnsiContentStyle` — Return a copy with the whole attribute set replaced.
- `foreground_color: AnsiColor | None` — read-only property. The foreground colour, or `None`.
- `background_color: AnsiColor | None` — read-only property. The background colour, or `None`.
- `underline_color: AnsiColor | None` — read-only property. The underline colour, or `None`.
- `attributes: Attributes` — read-only property. The attribute set.
- `apply(content: str) -> StyledContent` — Apply this style to `content`, producing a `StyledContent`.

## `Colored`

An ANSI foreground, background, or underline colour.

- `foreground(color: AnsiColor) -> Colored` — static; Create a foreground color value.
- `background(color: AnsiColor) -> Colored` — static; Create a background color value.
- `underline(color: AnsiColor) -> Colored` — static; Create an underline color value; terminal support varies.
- `parse_ansi(text: str) -> Colored | None` — static; Parse color parameters inside an ANSI SGR sequence, without `ESC[` or `m`; return `None` for invalid or unsupported values.
- `ansi_color_disabled() -> bool` — static; Return whether the `NO_COLOR` environment variable is nonempty.
- `ansi_color_disabled_memoized() -> bool` — static; Return the cached color-disabled flag, initially derived from `NO_COLOR`.
- `set_ansi_color_disabled(disabled: bool) -> None` — static; Override the cached color-disabled flag process-wide.
- `kind: str` — read-only property. `foreground`, `background`, or `underline`.
- `color: AnsiColor` — read-only property. The associated ANSI color.

## `StyledContent`

Content paired with a style, ready to print with `PrintStyledContent`.

- `StyledContent(content: str, style: AnsiContentStyle | None=None)` — constructor
- `content: str` — read-only property. The wrapped text.
- `style: AnsiContentStyle` — read-only property. The style applied to the text.
- `with_color(color: AnsiColor) -> StyledContent` — Return this text with the foreground colour replaced.
- `on(color: AnsiColor) -> StyledContent` — Return this text with the background colour replaced.
- `underline(color: AnsiColor) -> StyledContent` — Return this text with the underline colour replaced.
- `attribute(attribute: TextAttribute) -> StyledContent` — Return this text with the given attribute added.
- `__str__() -> str` — Return str(self).

## `TextAttribute`

A crossterm text attribute.

- `Reset: TextAttribute` — class attribute.
- `Bold: TextAttribute` — class attribute.
- `Dim: TextAttribute` — class attribute.
- `Italic: TextAttribute` — class attribute.
- `Underlined: TextAttribute` — class attribute.
- `DoubleUnderlined: TextAttribute` — class attribute.
- `Undercurled: TextAttribute` — class attribute.
- `Underdotted: TextAttribute` — class attribute.
- `Underdashed: TextAttribute` — class attribute.
- `SlowBlink: TextAttribute` — class attribute.
- `RapidBlink: TextAttribute` — class attribute.
- `Reverse: TextAttribute` — class attribute.
- `Hidden: TextAttribute` — class attribute.
- `CrossedOut: TextAttribute` — class attribute.
- `Fraktur: TextAttribute` — class attribute.
- `NoBold: TextAttribute` — class attribute.
- `NormalIntensity: TextAttribute` — class attribute.
- `NoItalic: TextAttribute` — class attribute.
- `NoUnderline: TextAttribute` — class attribute.
- `NoBlink: TextAttribute` — class attribute.
- `NoReverse: TextAttribute` — class attribute.
- `NoHidden: TextAttribute` — class attribute.
- `NotCrossedOut: TextAttribute` — class attribute.
- `Framed: TextAttribute` — class attribute.
- `Encircled: TextAttribute` — class attribute.
- `OverLined: TextAttribute` — class attribute.
- `NotFramedOrEncircled: TextAttribute` — class attribute.
- `NotOverLined: TextAttribute` — class attribute.
- `sgr() -> str` — The SGR parameter string for this attribute (e.g. `"1"` for bold).
- `bytes() -> int` — The bit used for this attribute in an `Attributes` set.
- `iterator() -> list[TextAttribute]` — static; All supported attributes, in Crossterm's variant order.

## `Attributes`

A set of crossterm text attributes.

- `Attributes()` — constructor
- `none() -> Attributes` — static; Create an empty attribute set.
- `with_attribute(attribute: TextAttribute) -> Attributes` — Return a copy of this set with `attribute` added.
- `without_attribute(attribute: TextAttribute) -> Attributes` — Return a copy of this set with `attribute` removed.
- `set(attribute: TextAttribute) -> None` — Add `attribute` to this set in place.
- `unset(attribute: TextAttribute) -> None` — Remove `attribute` from this set in place.
- `toggle(attribute: TextAttribute) -> None` — Toggle `attribute` in this set in place.
- `has(attribute: TextAttribute) -> bool` — Whether `attribute` is in this set.
- `extend(other: Attributes) -> None` — Add all attributes from `other` to this set in place.
- `is_empty() -> bool` — Whether this set contains no attributes.
- `__or__(other: Attributes, /) -> Attributes` — Return self|value.
- `__and__(other: Attributes, /) -> Attributes` — Return self&value.
- `__xor__(other: Attributes, /) -> Attributes` — Return self^value.
- `__ror__(other: Attributes, /) -> Attributes` — Return value|self.
- `__rand__(other: Attributes, /) -> Attributes` — Return value&self.
- `__rxor__(other: Attributes, /) -> Attributes` — Return value^self.

## `Print`

Print plain text.

- `Print(text: str)` — constructor
- `text: str` — read-only property. The text this command prints.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `PrintStyledContent`

Print text with an ANSI style applied.

- `PrintStyledContent(content: StyledContent)` — constructor
- `content: str` — read-only property. The wrapped text.
- `style: AnsiContentStyle` — read-only property. The style applied to the text.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetForegroundColor`

Set the foreground colour.

- `SetForegroundColor(color: AnsiColor)` — constructor
- `color: AnsiColor` — read-only property. The colour this command sets.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetBackgroundColor`

Set the background colour.

- `SetBackgroundColor(color: AnsiColor)` — constructor
- `color: AnsiColor` — read-only property. The colour this command sets.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetUnderlineColor`

Set the underline colour.

- `SetUnderlineColor(color: AnsiColor)` — constructor
- `color: AnsiColor` — read-only property. The colour this command sets.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetColors`

Set foreground and/or background colours in one command.

- `SetColors(colors: AnsiColors)` — constructor
- `colors: AnsiColors` — read-only property. The colours this command sets.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetStyle`

Set colours and attributes from an `AnsiContentStyle`.

- `SetStyle(style: AnsiContentStyle)` — constructor
- `style: AnsiContentStyle` — read-only property. The style this command applies.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `ResetColor`

Reset foreground and background colours to the terminal defaults.

- `ResetColor()` — constructor
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetAttribute`

Set a single text attribute.

- `SetAttribute(attribute: TextAttribute)` — constructor
- `attribute: TextAttribute` — read-only property. The attribute this command sets.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.

## `SetAttributes`

Set several text attributes at once.

- `SetAttributes(attributes: Attributes)` — constructor
- `attributes: Attributes` — read-only property. The attribute set this command applies.
- `execute() -> None` — Write to stdout and flush.
- `queue() -> None` — Write to stdout without explicitly flushing; stdout may flush independently.
