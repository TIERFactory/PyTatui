"""Terminal lifecycle and opt-in input-mode regression tests."""

import asyncio
import os
import sys

import pytatui as rt
import pytest
from pytatui import app

from .test_inline_viewport import run_in_pty

MODE_COMMANDS = (
    "EnableMouseCapture",
    "EnableBracketedPaste",
    "EnableFocusChange",
    "PushKeyboardEnhancementFlags",
    "PopKeyboardEnhancementFlags",
    "DisableFocusChange",
    "DisableBracketedPaste",
    "DisableMouseCapture",
)


@pytest.fixture
def commands(monkeypatch):
    calls = []
    failures = {}

    def command(name):
        class Command:
            def __init__(self, *args):
                self.args = args

            def execute(self):
                calls.append(name)
                if name in failures:
                    raise failures[name]

        return Command

    for name in MODE_COMMANDS:
        monkeypatch.setattr(rt, name, command(name))
    return calls, failures


def all_modes():
    return rt.managed_input_modes(
        mouse=True,
        bracketed_paste=True,
        focus=True,
        keyboard_flags=rt.KeyboardEnhancementFlags.disambiguate_escape_codes(),
    )


def test_modes_are_opt_in_and_clean_up_in_reverse_order(commands):
    calls, _ = commands
    with rt.Terminal.with_backend(rt.TestBackend(5, 2)) as term:
        with rt.managed_input_modes():
            assert calls == []
        with all_modes():
            assert term.size() == rt.Size(5, 2)
            assert calls == list(MODE_COMMANDS[:4])
    assert calls == list(MODE_COMMANDS)


def test_setup_failure_rolls_back_attempted_modes_and_reports_all_errors(commands, capsys):
    calls, failures = commands
    original = RuntimeError("focus setup failed")
    failures["EnableFocusChange"] = original
    failures["DisableFocusChange"] = OSError("focus rollback failed")
    failures["DisableMouseCapture"] = OSError("mouse rollback failed")

    with pytest.raises(RuntimeError) as raised:
        with all_modes():
            pytest.fail("setup must not enter the body")

    assert raised.value is original
    assert calls == [
        "EnableMouseCapture",
        "EnableBracketedPaste",
        "EnableFocusChange",
        "DisableFocusChange",
        "DisableBracketedPaste",
        "DisableMouseCapture",
    ]
    stderr = capsys.readouterr().err
    assert "focus rollback failed" in stderr
    assert "mouse rollback failed" in stderr


@pytest.mark.parametrize("failing_index", range(4))
def test_each_partial_setup_rolls_back_including_the_attempted_command(commands, failing_index):
    calls, failures = commands
    failure = OSError("setup failed")
    failures[MODE_COMMANDS[failing_index]] = failure
    with pytest.raises(OSError) as raised:
        with all_modes():
            pytest.fail("setup must not enter the body")
    assert raised.value is failure
    assert calls == list(MODE_COMMANDS[: failing_index + 1]) + list(
        MODE_COMMANDS[7 - failing_index :]
    )


def test_modes_report_multiple_cleanup_failures_without_masking_body(commands, capsys):
    calls, failures = commands
    failures["PopKeyboardEnhancementFlags"] = OSError("keyboard cleanup failed")
    failures["DisableBracketedPaste"] = OSError("paste cleanup failed")
    original = ValueError("application failed")

    with pytest.raises(ValueError) as raised:
        with all_modes():
            raise original

    assert raised.value is original
    assert calls == list(MODE_COMMANDS)
    stderr = capsys.readouterr().err
    assert "keyboard cleanup failed" in stderr
    assert "paste cleanup failed" in stderr


def test_modes_raise_first_cleanup_failure_and_report_the_rest(commands, capsys):
    calls, failures = commands
    first = OSError("keyboard cleanup failed")
    failures["PopKeyboardEnhancementFlags"] = first
    failures["DisableMouseCapture"] = OSError("mouse cleanup failed")

    with pytest.raises(OSError) as raised:
        with all_modes():
            pass

    assert raised.value is first
    assert calls == list(MODE_COMMANDS)
    assert "mouse cleanup failed" in capsys.readouterr().err


def test_cleanup_failure_is_not_suppressed_inside_an_unrelated_except_block(commands):
    _, failures = commands
    error = OSError("cleanup failed")
    failures["DisableMouseCapture"] = error
    try:
        raise LookupError("already handled")
    except LookupError:
        with pytest.raises(OSError) as raised:
            with rt.managed_input_modes(mouse=True):
                pass
    assert raised.value is error


def test_broken_stderr_does_not_replace_the_application_exception(commands, monkeypatch):
    _, failures = commands
    failures["DisableMouseCapture"] = OSError("cleanup failed")
    original = ValueError("application failed")

    class BrokenStderr:
        def write(self, _message):
            raise OSError("stderr is closed")

    with monkeypatch.context() as patch:
        patch.setattr(sys, "stderr", BrokenStderr())
        with pytest.raises(ValueError) as raised:
            with rt.managed_input_modes(mouse=True):
                raise original
    assert raised.value is original


class FakeTerminal:
    calls = []
    start_error = None
    restore_error = None

    def __init__(self, inline_height=None):
        self.calls.append("construct")

    def __enter__(self):
        self.calls.append("enter")
        if self.start_error is not None:
            raise self.start_error
        return self

    def restore(self):
        self.calls.append("restore")
        if self.restore_error is not None:
            raise self.restore_error


@pytest.fixture
def fake_terminal(monkeypatch):
    FakeTerminal.calls = []
    FakeTerminal.start_error = None
    FakeTerminal.restore_error = None
    monkeypatch.setattr(app, "Terminal", FakeTerminal)
    return FakeTerminal


def test_async_terminal_setup_failure_does_not_leave_a_false_active_state(fake_terminal):
    async def check():
        terminal = rt.AsyncTerminal()
        fake_terminal.start_error = RuntimeError("start failed")
        with pytest.raises(RuntimeError, match="start failed"):
            async with terminal:
                pytest.fail("setup must not enter the body")
        assert "active=False" in repr(terminal)
        fake_terminal.start_error = None
        async with terminal:
            pass
        assert fake_terminal.calls == [
            "construct",
            "enter",
            "restore",
            "construct",
            "enter",
            "restore",
        ]

    asyncio.run(check())


def test_async_setup_rollback_failure_keeps_driver_for_retry(fake_terminal, capsys):
    async def check():
        terminal = rt.AsyncTerminal()
        original = RuntimeError("start failed")
        fake_terminal.start_error = original
        fake_terminal.restore_error = OSError("rollback failed")
        with pytest.raises(RuntimeError) as raised:
            async with terminal:
                pytest.fail("setup must not enter the body")
        assert raised.value is original
        assert "active=True" in repr(terminal)
        fake_terminal.restore_error = None
        terminal.restore()
        assert "active=False" in repr(terminal)
        assert fake_terminal.calls == ["construct", "enter", "restore", "restore"]

    asyncio.run(check())
    assert "rollback failed" in capsys.readouterr().err


def test_async_terminal_does_not_overwrite_an_active_driver(fake_terminal):
    async def check():
        terminal = rt.AsyncTerminal()
        async with terminal:
            with pytest.raises(RuntimeError, match="active"):
                await terminal.__aenter__()
        assert fake_terminal.calls == ["construct", "enter", "restore"]

    asyncio.run(check())


def test_async_terminal_cleanup_failure_is_raised_and_can_be_retried(fake_terminal):
    async def check():
        terminal = rt.AsyncTerminal()
        error = OSError("terminal cleanup failed")
        fake_terminal.restore_error = error
        with pytest.raises(OSError) as raised:
            async with terminal:
                pass
        assert raised.value is error
        assert "active=True" in repr(terminal)
        fake_terminal.restore_error = None
        terminal.restore()
        assert "active=False" in repr(terminal)
        assert fake_terminal.calls == ["construct", "enter", "restore", "restore"]

    asyncio.run(check())


def test_async_terminal_preserves_body_exception_on_cleanup_failure(fake_terminal, capsys):
    async def check():
        terminal = rt.AsyncTerminal()
        original = ValueError("body failed")
        fake_terminal.restore_error = OSError("cleanup failed")
        with pytest.raises(ValueError) as raised:
            async with terminal:
                raise original
        assert raised.value is original
        fake_terminal.restore_error = None
        terminal.restore()

    asyncio.run(check())
    assert "cleanup failed" in capsys.readouterr().err


def test_async_cancellation_keeps_primary_and_reports_every_cleanup_failure(
    fake_terminal, commands, capsys
):
    calls, failures = commands
    failures["PopKeyboardEnhancementFlags"] = OSError("keyboard cleanup failed")
    failures["DisableMouseCapture"] = OSError("mouse cleanup failed")
    fake_terminal.restore_error = OSError("terminal cleanup failed")

    async def check():
        ready = asyncio.Event()
        terminal = rt.AsyncTerminal()

        async def worker():
            async with terminal:
                with all_modes():
                    ready.set()
                    await asyncio.Event().wait()

        task = asyncio.create_task(worker())
        ready_task = asyncio.create_task(ready.wait())
        done, _ = await asyncio.wait(
            {task, ready_task}, timeout=5, return_when=asyncio.FIRST_COMPLETED
        )
        if not done:
            task.cancel()
            ready_task.cancel()
            pytest.fail("worker did not enter its managed modes")
        if task in done:
            ready_task.cancel()
            await task
        task.cancel()
        with pytest.raises(asyncio.CancelledError):
            await task
        assert calls == list(MODE_COMMANDS)
        assert fake_terminal.calls == ["construct", "enter", "restore"]
        fake_terminal.restore_error = None
        terminal.restore()

    asyncio.run(check())
    stderr = capsys.readouterr().err
    assert "keyboard cleanup failed" in stderr
    assert "mouse cleanup failed" in stderr
    assert "terminal cleanup failed" in stderr


def test_terminal_exit_accepts_existing_keyword_parameter_names():
    terminal = rt.Terminal.with_backend(rt.TestBackend(2, 1))
    assert terminal.__exit__(_exc_type=None, _exc_val=None, _exc_tb=None) is False


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
@pytest.mark.parametrize(
    "source",
    [
        "import time; time.sleep(30)",
        "import os, time; [os.close(fd) for fd in (0, 1, 2)]; time.sleep(30)",
    ],
)
def test_pty_harness_terminates_a_stuck_child(source):
    import time

    started = time.monotonic()
    with pytest.raises(TimeoutError, match="PTY child timed out"):
        run_in_pty(source, timeout=0.3)
    assert time.monotonic() - started < 10


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_pty_harness_reports_a_child_failure():
    with pytest.raises(AssertionError, match="child failed"):
        run_in_pty("raise RuntimeError('child failed')")


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_pty_termios_reprocesses_pending_input_without_hiding_mode_changes():
    output = run_in_pty(
        """
        import os
        import select
        import sys
        import termios
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        rt.enable_raw_mode()
        assert rt.is_raw_mode_enabled()
        assert not termios.tcgetattr(0)[3] & termios.ICANON
        rt.disable_raw_mode()
        assert not rt.is_raw_mode_enabled()
        if sys.platform.startswith("linux"):
            # Linux doesn't set or reprocess PENDIN on this transition.
            pending = termios.tcgetattr(0)
            pending[3] |= termios.PENDIN
            termios.tcsetattr(0, termios.TCSANOW, pending)
            system_select = select.select
            def simulate_darwin_select(*args):
                assert args == ([0], [], [], 0)
                ready = system_select(*args)
                pending = termios.tcgetattr(0)
                pending[3] &= ~termios.PENDIN
                termios.tcsetattr(0, termios.TCSANOW, pending)
                return ready
            select.select = simulate_darwin_select

        if sys.platform == "darwin" or sys.platform.startswith("linux"):
            pending = termios.tcgetattr(0)
            expected = before[:]
            expected[3] |= termios.PENDIN
            assert pending == expected and pending != before, (before, pending)
        restored = pty_termios()
        assert restored == before, (before, restored)
        if sys.platform.startswith("linux"):
            select.select = system_select

        def expect_mismatch():
            try:
                assert_pty_termios(before)
            except AssertionError as exc:
                assert "expected" in str(exc) and "got" in str(exc)
            else:
                raise AssertionError("changed terminal settings were accepted")

        for index, flag in (
            (0, termios.ICRNL), (1, termios.OPOST), (2, termios.CLOCAL),
            (3, termios.ECHO), (3, termios.ICANON),
        ):
            changed = termios.tcgetattr(0)
            changed[index] ^= flag
            termios.tcsetattr(0, termios.TCSANOW, changed)
            observed = pty_termios()
            assert observed[index] & flag == changed[index] & flag, (changed, observed)
            expect_mismatch()
            termios.tcsetattr(0, termios.TCSANOW, before)
            assert_pty_termios(before)

        changed = termios.tcgetattr(0)
        speed = termios.B19200 if before[5] != termios.B19200 else termios.B9600
        changed[4] = changed[5] = speed
        termios.tcsetattr(0, termios.TCSANOW, changed)
        observed = pty_termios()
        assert observed[4:6] == [speed, speed]
        expect_mismatch()
        termios.tcsetattr(0, termios.TCSANOW, before)
        assert_pty_termios(before)

        changed = termios.tcgetattr(0)
        changed[6][termios.VERASE] = b"x" if before[6][termios.VERASE] != b"x" else b"y"
        termios.tcsetattr(0, termios.TCSANOW, changed)
        observed = pty_termios()
        assert observed[6][termios.VERASE] == changed[6][termios.VERASE]
        expect_mismatch()
        termios.tcsetattr(0, termios.TCSANOW, before)
        assert_pty_termios(before)

        print("PTY-INPUT-READY", flush=True)
        assert select.select([0], [], [], 5)[0] == [0]
        assert_pty_termios(before)
        assert os.read(0, 1) == b"\\n"
        print("PTY-TERMIOS-OK", flush=True)
        """,
        timeout=7,
        send_on=b"PTY-INPUT-READY",
    )
    assert b"PTY-TERMIOS-OK" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_terminal_still_restores_raw_mode_it_enables():
    output = run_in_pty("""
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        assert not rt.is_raw_mode_enabled()
        with rt.Terminal():
            assert rt.is_raw_mode_enabled()
        assert not rt.is_raw_mode_enabled()
        assert_pty_termios(before)
        print("OWNED-RAW-RESTORED", flush=True)
    """)
    assert b"OWNED-RAW-RESTORED" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_caller_owned_raw_mode_survives_terminal_contexts():
    output = run_in_pty("""
        import asyncio
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        rt.enable_raw_mode()
        raw = pty_termios()
        def assert_caller_raw():
            assert rt.is_raw_mode_enabled()
            assert_pty_termios(raw)

        try:
            with rt.Terminal():
                assert_caller_raw()
            assert_caller_raw()
            try:
                with rt.Terminal():
                    raise ValueError("application failed")
            except ValueError:
                pass
            assert_caller_raw()
            terminal = rt.init()
            try:
                assert_caller_raw()
            finally:
                terminal.restore()
            assert_caller_raw()
            rt.run(lambda terminal: assert_caller_raw())
            assert_caller_raw()

            async def main():
                async with rt.AsyncTerminal():
                    assert_caller_raw()
                assert_caller_raw()
            asyncio.run(main())
        finally:
            rt.disable_raw_mode()
        assert not rt.is_raw_mode_enabled()
        assert_pty_termios(before)
        print("CALLER-RAW-PRESERVED", flush=True)
    """)
    assert b"CALLER-RAW-PRESERVED" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_failed_terminal_setup_preserves_caller_owned_raw_mode():
    output = run_in_pty("""
        import os
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        rt.enable_raw_mode()
        raw = pty_termios()
        terminal = rt.Terminal()
        saved = os.dup(1)
        try:
            reader, writer = os.pipe()
            os.close(reader)
            os.dup2(writer, 1)
            os.close(writer)
            try:
                terminal.__enter__()
            except rt.BackendError:
                pass
            else:
                raise AssertionError("terminal startup unexpectedly succeeded")
            finally:
                os.dup2(saved, 1)
                os.close(saved)
            terminal.restore()
            assert rt.is_raw_mode_enabled()
            assert_pty_termios(raw)
        finally:
            rt.disable_raw_mode()
        assert_pty_termios(before)
        print("CALLER-RAW-AFTER-ROLLBACK", flush=True)
    """)
    assert b"CALLER-RAW-AFTER-ROLLBACK" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
@pytest.mark.parametrize("prompt_name", ["prompt_text", "prompt_password"])
def test_prompt_submit_restores_raw_mode_it_enables(prompt_name):
    output = run_in_pty(
        f"""
        import signal
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        signal.signal(signal.SIGALRM, signal.SIG_DFL)
        signal.alarm(5)
        before = pty_termios()
        assert not rt.is_raw_mode_enabled()
        assert getattr(rt, {prompt_name!r})("PROMPT-READY") == ""
        assert not rt.is_raw_mode_enabled()
        assert_pty_termios(before)
        signal.alarm(0)
        print("PROMPT-OWNED-RAW-RESTORED", flush=True)
        """,
        timeout=7,
        send_on=b"PROMPT-READY",
    )
    assert b"PROMPT-OWNED-RAW-RESTORED" in output
    assert output.index(b"\x1b[?1049h") < output.index(b"\x1b[?1049l")


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
@pytest.mark.parametrize("prompt_name", ["prompt_text", "prompt_password"])
def test_prompt_submit_preserves_caller_owned_raw_mode(prompt_name):
    output = run_in_pty(
        f"""
        import signal
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        signal.signal(signal.SIGALRM, signal.SIG_DFL)
        signal.alarm(5)
        before = pty_termios()
        rt.enable_raw_mode()
        raw = pty_termios()
        try:
            assert getattr(rt, {prompt_name!r})("PROMPT-READY") == ""
            assert rt.is_raw_mode_enabled()
            assert_pty_termios(raw)
        finally:
            rt.disable_raw_mode()
        assert_pty_termios(before)
        signal.alarm(0)
        print("PROMPT-CALLER-RAW-PRESERVED", flush=True)
        """,
        timeout=7,
        send_on=b"PROMPT-READY",
    )
    assert b"PROMPT-CALLER-RAW-PRESERVED" in output
    assert output.index(b"\x1b[?1049h") < output.index(b"\x1b[?1049l")


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
@pytest.mark.parametrize("prompt_name", ["prompt_text", "prompt_password"])
@pytest.mark.parametrize("caller_raw", [False, True])
def test_prompt_start_failure_restores_only_owned_raw_mode(prompt_name, caller_raw):
    output = run_in_pty(
        f"""
        import os
        import signal
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        signal.signal(signal.SIGALRM, signal.SIG_DFL)
        signal.alarm(5)
        before = pty_termios()
        if {caller_raw!r}:
            rt.enable_raw_mode()
        raw = pty_termios()
        saved = os.dup(1)
        try:
            reader, writer = os.pipe()
            os.close(reader)
            os.dup2(writer, 1)
            os.close(writer)
            try:
                getattr(rt, {prompt_name!r})("PROMPT-START")
            except RuntimeError as exc:
                message = str(exc)
            else:
                raise AssertionError("prompt startup unexpectedly succeeded")
            finally:
                os.dup2(saved, 1)
                os.close(saved)
            assert "rollback" in message.lower()
            assert rt.is_raw_mode_enabled() == {caller_raw!r}
            assert_pty_termios(raw)
        finally:
            if {caller_raw!r}:
                rt.disable_raw_mode()
        assert_pty_termios(before)
        signal.alarm(0)
        print("PROMPT-START-RAW-OK", flush=True)
        """,
        timeout=7,
    )
    assert b"PROMPT-START-RAW-OK" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_real_terminal_modes_compose_with_terminal_init_and_async_terminal():
    output = run_in_pty("""
        import asyncio
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        flags = rt.KeyboardEnhancementFlags.disambiguate_escape_codes()
        def modes():
            return rt.managed_input_modes(
                mouse=True, bracketed_paste=True, focus=True, keyboard_flags=flags
            )

        with rt.Terminal(), modes():
            print("SYNC-BODY", flush=True)
        term = rt.init()
        try:
            with modes():
                print("INIT-BODY", flush=True)
        finally:
            term.restore()
        async def main():
            async with rt.AsyncTerminal():
                with modes():
                    print("ASYNC-BODY", flush=True)
        asyncio.run(main())
        assert_pty_termios(before)
        print("LIFECYCLES-DONE", flush=True)
    """)
    assert b"LIFECYCLES-DONE" in output
    enables = [
        rt.command_ansi(rt.EnableMouseCapture()).encode(),
        rt.command_ansi(rt.EnableBracketedPaste()).encode(),
        rt.command_ansi(rt.EnableFocusChange()).encode(),
        rt.command_ansi(
            rt.PushKeyboardEnhancementFlags(
                rt.KeyboardEnhancementFlags.disambiguate_escape_codes()
            )
        ).encode(),
    ]
    disables = [
        rt.command_ansi(rt.PopKeyboardEnhancementFlags()).encode(),
        rt.command_ansi(rt.DisableFocusChange()).encode(),
        rt.command_ansi(rt.DisableBracketedPaste()).encode(),
        rt.command_ansi(rt.DisableMouseCapture()).encode(),
    ]
    start = 0
    for body in (b"SYNC-BODY", b"INIT-BODY", b"ASYNC-BODY"):
        for sequence in enables:
            start = output.index(sequence, start) + len(sequence)
        start = output.index(body, start) + len(body)
        for sequence in disables:
            start = output.index(sequence, start) + len(sequence)


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_native_terminal_preserves_body_exception_and_can_retry_cleanup():
    output = run_in_pty("""
        import os
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        terminal = rt.Terminal()
        saved = None
        try:
            with terminal:
                saved = os.dup(1)
                reader, writer = os.pipe()
                os.close(reader)
                os.dup2(writer, 1)
                os.close(writer)
                raise ValueError("application failed")
        except ValueError as exc:
            assert str(exc) == "application failed"
        finally:
            if saved is not None:
                os.dup2(saved, 1)
                os.close(saved)
        terminal.restore()
        assert_pty_termios(before)
        print("PRIMARY-AND-RETRY-OK", flush=True)
    """)
    assert b"PRIMARY-AND-RETRY-OK" in output
    assert b"terminal cleanup failed" in output
    assert b"cursor" in output.lower()
    assert b"alternate" in output.lower()


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_native_terminal_raises_all_cleanup_failures_after_normal_exit():
    output = run_in_pty("""
        import os
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        terminal = rt.Terminal()
        saved = os.dup(1)
        try:
            try:
                with terminal:
                    reader, writer = os.pipe()
                    os.close(reader)
                    os.dup2(writer, 1)
                    os.close(writer)
            except rt.BackendError as exc:
                assert "cursor" in str(exc).lower()
                assert "alternate" in str(exc).lower()
            else:
                raise AssertionError("cleanup failure was swallowed")
        finally:
            os.dup2(saved, 1)
            os.close(saved)
        terminal.restore()
        assert_pty_termios(before)
        print("CONTEXT-RAISED-CLEANUP-ERROR", flush=True)
    """)
    assert b"CONTEXT-RAISED-CLEANUP-ERROR" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_native_terminal_setup_rollback_reports_failure_and_can_be_retried():
    output = run_in_pty("""
        import os
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        terminal = rt.Terminal()
        saved = os.dup(1)
        reader, writer = os.pipe()
        os.close(reader)
        os.dup2(writer, 1)
        os.close(writer)
        try:
            terminal.__enter__()
        except rt.BackendError as exc:
            message = str(exc)
        else:
            raise AssertionError("terminal startup unexpectedly succeeded")
        finally:
            os.dup2(saved, 1)
            os.close(saved)
        assert "rollback" in message.lower()
        terminal.restore()
        assert_pty_termios(before)
        print("ROLLBACK-RETRY-OK", flush=True)
    """)
    assert b"ROLLBACK-RETRY-OK" in output
    assert b"\x1b[?1049l" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_init_reports_setup_rollback_failure_and_restores_raw_mode():
    output = run_in_pty("""
        import os
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        saved = os.dup(1)
        reader, writer = os.pipe()
        os.close(reader)
        os.dup2(writer, 1)
        os.close(writer)
        try:
            rt.init()
        except rt.BackendError as exc:
            message = str(exc)
        else:
            raise AssertionError("terminal startup unexpectedly succeeded")
        finally:
            os.dup2(saved, 1)
            os.close(saved)
        assert "rollback" in message.lower()
        assert_pty_termios(before)
        rt.try_restore()
        print("INIT-ROLLBACK-OK", flush=True)
    """)
    assert b"INIT-ROLLBACK-OK" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_module_restore_and_try_restore_release_raw_mode():
    output = run_in_pty("""
        import pytatui as rt
        from tests.python.test_inline_viewport import assert_pty_termios, pty_termios

        before = pty_termios()
        rt.enable_raw_mode()
        rt.restore()
        assert_pty_termios(before)
        rt.enable_raw_mode()
        rt.try_restore()
        assert_pty_termios(before)
        print("MODULE-RESTORE-OK", flush=True)
    """)
    assert b"MODULE-RESTORE-OK" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_run_reports_cleanup_failure_after_successful_application():
    output = run_in_pty("""
        import os
        import pytatui as rt

        saved = os.dup(1)
        terminals = []
        def application(terminal):
            terminals.append(terminal)
            reader, writer = os.pipe()
            os.close(reader)
            os.dup2(writer, 1)
            os.close(writer)
        try:
            try:
                rt.run(application)
            except rt.BackendError as exc:
                assert "cursor" in str(exc).lower()
                assert "alternate" in str(exc).lower()
            else:
                raise AssertionError("cleanup failure was swallowed")
        finally:
            os.dup2(saved, 1)
            os.close(saved)
        terminals[0].restore()
        print("RUN-RAISED-CLEANUP-ERROR", flush=True)
    """)
    assert b"RUN-RAISED-CLEANUP-ERROR" in output


@pytest.mark.skipif(os.name != "posix", reason="needs a pty")
def test_run_preserves_application_exception_and_reports_cleanup_failure():
    output = run_in_pty("""
        import os
        import pytatui as rt

        saved = os.dup(1)
        terminals = []
        def application(terminal):
            terminals.append(terminal)
            reader, writer = os.pipe()
            os.close(reader)
            os.dup2(writer, 1)
            os.close(writer)
            raise ValueError("application failed")
        try:
            try:
                rt.run(application)
            except ValueError as exc:
                assert str(exc) == "application failed"
            else:
                raise AssertionError("application error was lost")
        finally:
            os.dup2(saved, 1)
            os.close(saved)
        terminals[0].restore()
        print("RUN-PRESERVED-PRIMARY", flush=True)
    """)
    assert b"RUN-PRESERVED-PRIMARY" in output
    assert b"terminal cleanup failed" in output
    assert b"cursor" in output.lower()
    assert b"alternate" in output.lower()
