"""Explicit, scoped management of Crossterm input modes."""

from __future__ import annotations

import sys
import traceback
from collections.abc import Callable, Iterator
from contextlib import contextmanager

import pytatui as _pytatui

from ._pytatui import KeyboardEnhancementFlags


def _report_cleanup_error(error: BaseException) -> None:
    """Report a secondary failure without replacing the active exception."""
    try:
        sys.stderr.write("pytatui: terminal cleanup failed:\n")
        traceback.print_exception(type(error), error, error.__traceback__, chain=False)
    except BaseException:
        # A broken stderr must not replace the application exception either.
        pass


@contextmanager
def managed_input_modes(
    *,
    mouse: bool = False,
    bracketed_paste: bool = False,
    focus: bool = False,
    keyboard_flags: KeyboardEnhancementFlags | None = None,
) -> Iterator[None]:
    """Enable selected input modes for a ``with`` block and undo them on exit.

    Nest this inside an active ``Terminal`` or ``AsyncTerminal`` (a normal
    ``with`` also works inside ``async with``). A failed setup is rolled back,
    including the command that failed, which may have been partly written.

    This guard does not discover pre-existing modes or track commands issued
    elsewhere. Do not overlap guards or manual commands for the same mode.
    A failed write can leave the terminal's actual mode state uncertain.
    """
    cleanup: list[Callable[[], None]] = []

    def enable(start: Callable[[], None], stop: Callable[[], None]) -> None:
        cleanup.append(stop)
        start()

    def restore() -> list[BaseException]:
        errors: list[BaseException] = []
        while cleanup:
            try:
                cleanup.pop()()
            except BaseException as error:
                errors.append(error)
        return errors

    try:
        if mouse:
            enable(
                _pytatui.EnableMouseCapture().execute,
                _pytatui.DisableMouseCapture().execute,
            )
        if bracketed_paste:
            enable(
                _pytatui.EnableBracketedPaste().execute,
                _pytatui.DisableBracketedPaste().execute,
            )
        if focus:
            enable(
                _pytatui.EnableFocusChange().execute,
                _pytatui.DisableFocusChange().execute,
            )
        if keyboard_flags is not None:
            enable(
                _pytatui.PushKeyboardEnhancementFlags(keyboard_flags).execute,
                _pytatui.PopKeyboardEnhancementFlags().execute,
            )
        yield
    except BaseException:
        for cleanup_error in restore():
            _report_cleanup_error(cleanup_error)
        raise
    else:
        errors = restore()
        if errors:
            for cleanup_error in errors[1:]:
                _report_cleanup_error(cleanup_error)
            raise errors[0]
