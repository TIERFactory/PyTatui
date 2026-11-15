"""Exercise the native terminal against Windows' real pseudo console."""

import ctypes
import os
import re
import signal
import subprocess
import sys
import textwrap
import time

import pytest

pytestmark = pytest.mark.skipif(sys.platform != "win32", reason="requires Windows ConPTY")


def _run_conpty(source, actions=(), timeout=20):
    if not hasattr(ctypes.windll.kernel32, "CreatePseudoConsole"):
        pytest.skip("Windows does not provide the ConPTY API")

    from winpty import PTY, Backend

    terminal = PTY(80, 24, backend=Backend.ConPTY)
    output = ""
    pending = list(actions)
    try:
        cmdline = " " + subprocess.list2cmdline(["-u", "-c", textwrap.dedent(source)])
        assert terminal.spawn(sys.executable, cmdline=cmdline), "ConPTY child did not start"
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            output += terminal.read(blocking=False)
            if pending and pending[0][0] in output:
                _, action = pending.pop(0)
                action(terminal)
            if terminal.iseof():
                break
            time.sleep(0.01)
        else:
            pytest.fail(f"ConPTY child timed out; output:\n{output!r}")

        assert terminal.get_exitstatus() == 0, f"ConPTY child failed; output:\n{output!r}"
        assert not pending, f"ConPTY child did not reach {pending[0][0]!r}; output:\n{output!r}"
        return output
    finally:
        if terminal.pid and terminal.isalive():
            try:
                os.kill(terminal.pid, signal.SIGTERM)
            except OSError:
                if terminal.isalive():
                    raise
            deadline = time.monotonic() + 5
            while terminal.isalive() and time.monotonic() < deadline:
                time.sleep(0.01)
            assert not terminal.isalive(), "ConPTY child could not be terminated"


def test_native_terminal_draws_reads_key_resizes_and_restores():
    output = _run_conpty(
        """
        import time
        import pytatui as rt

        with rt.Terminal() as terminal:
            assert rt.is_raw_mode_enabled()
            completed = terminal.draw(
                lambda frame: frame.render_widget("CONPTY-DRAW", frame.area)
            )
            assert completed.buffer.get_string(0, 0, 11) == "CONPTY-DRAW"
            print("INPUT-READY", flush=True)
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline:
                event = terminal.poll_event(200)
                if event is not None:
                    assert event.code == "k", event.code
                    break
            else:
                raise AssertionError("keyboard event not received")

            print("RESIZE-READY", flush=True)
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline:
                events = terminal.poll_events(200)
                if any(event.name == "resize" and event.as_resize_event() == (90, 30)
                       for event in events):
                    break
            else:
                raise AssertionError("resize event not received")
            completed = terminal.draw(lambda frame: None)
            assert (completed.buffer.area.width, completed.buffer.area.height) == (90, 30)

        assert not rt.is_raw_mode_enabled()
        print("CLEANUP-OK", flush=True)
        """,
        actions=(
            ("INPUT-READY", lambda terminal: terminal.write("k")),
            ("RESIZE-READY", lambda terminal: terminal.set_size(90, 30)),
        ),
    )
    assert "CONPTY-DRAW" in output
    assert "CLEANUP-OK" in output
    assert output.index("\x1b[?1049h") < output.index("\x1b[?1049l")
    assert output.index("\x1b[?1049l") < output.index("CLEANUP-OK")
    assert "\x1b[?25h" in output[: output.index("CLEANUP-OK")]


def test_native_terminal_restores_after_draw_and_context_exceptions():
    output = _run_conpty(
        """
        import ctypes
        import msvcrt
        import sys
        import pytatui as rt

        def input_mode():
            mode = ctypes.c_ulong()
            handle = ctypes.c_void_p(msvcrt.get_osfhandle(sys.stdin.fileno()))
            if not ctypes.windll.kernel32.GetConsoleMode(handle, ctypes.byref(mode)):
                raise ctypes.WinError()
            return mode.value

        original_mode = input_mode()
        saved = []
        try:
            with rt.Terminal() as terminal:
                def fail(frame):
                    saved.append(frame)
                    frame.render_widget("NOT-COMMITTED", frame.area)
                    raise ValueError("draw failed")

                try:
                    terminal.try_draw(fail)
                except ValueError as error:
                    assert str(error) == "draw failed"
                else:
                    raise AssertionError("draw exception was swallowed")
                try:
                    saved[0].area
                except RuntimeError:
                    pass
                else:
                    raise AssertionError("failed frame remained active")

                terminal.draw(lambda frame: frame.render_widget("RECOVERED", frame.area))
                raise LookupError("context failed")
        except LookupError as error:
            assert str(error) == "context failed"
        else:
            raise AssertionError("context exception was swallowed")
        assert not rt.is_raw_mode_enabled()
        assert input_mode() == original_mode
        print("EXCEPTION-CLEANUP-OK", flush=True)
        """
    )
    assert "RECOVERED" in output
    assert "NOT-COMMITTED" not in output
    assert "EXCEPTION-CLEANUP-OK" in output


@pytest.mark.parametrize("keyboard", [False, True], ids=["basic", "keyboard-flags"])
@pytest.mark.parametrize("body_raises", [False, True], ids=["normal", "exception"])
def test_managed_input_modes_restore_conpty(keyboard, body_raises):
    output = _run_conpty(
        f"""
        import ctypes
        import msvcrt
        import sys
        import pytatui as rt

        def input_mode():
            mode = ctypes.c_ulong()
            handle = ctypes.c_void_p(msvcrt.get_osfhandle(sys.stdin.fileno()))
            if not ctypes.windll.kernel32.GetConsoleMode(handle, ctypes.byref(mode)):
                raise ctypes.WinError()
            return mode.value

        original_mode = input_mode()
        flags = (
            rt.KeyboardEnhancementFlags.disambiguate_escape_codes()
            if {keyboard} else None
        )
        with rt.Terminal() as terminal:
            raw_mode = input_mode()
            entered = False
            print("MODES-BEGIN", flush=True)
            try:
                with rt.managed_input_modes(
                    mouse=True, bracketed_paste=True, focus=True, keyboard_flags=flags
                ):
                    entered = True
                    assert terminal.size().width > 0
                    print("MODES-BODY", flush=True)
                    if {body_raises}:
                        raise ValueError("guard body failed")
            except rt.BackendError as error:
                if entered or flags is None or (
                    "Keyboard progressive enhancement not implemented" not in str(error)
                ):
                    raise
                print("KEYBOARD-UNSUPPORTED", flush=True)
            except ValueError as error:
                assert {body_raises} and str(error) == "guard body failed"
            else:
                assert not {body_raises}, "body exception was swallowed"
            assert input_mode() == raw_mode, "input mode not restored by guard"
            print("MODES-END", flush=True)
        assert input_mode() == original_mode, "input mode not restored by terminal"
        print("TERMINAL-RESTORED", flush=True)
        """
    )
    section = output.split("MODES-BEGIN", 1)[1].split("MODES-END", 1)[0]
    body = section.find("MODES-BODY")
    if body == -1:
        assert keyboard and "KEYBOARD-UNSUPPORTED" in section
    else:
        assert "KEYBOARD-UNSUPPORTED" not in section
        assert "pytatui: terminal cleanup failed" not in section
    assert "TERMINAL-RESTORED" in output

    # ConPTY may consume or combine VT requests; only check modes it forwards.
    changes = [
        (match.start(), {int(mode) for mode in match.group(1).split(";")}, match.group(2))
        for match in re.finditer(r"\x1b\[\?([0-9;]+)([hl])", section)
    ]
    for modes in ({1000, 1002, 1003, 1006, 1015}, {1004}, {2004}):
        enabled = [
            position
            for position, values, state in changes
            if state == "h" and values & modes and (body == -1 or position < body)
        ]
        if enabled:
            after = body if body != -1 else enabled[0]
            assert any(
                position > after and state == "l" and values & modes
                for position, values, state in changes
            ), f"forwarded mode was not disabled: {section!r}"


@pytest.mark.parametrize("body_raises", [False, True], ids=["normal", "exception"])
def test_terminal_preserves_caller_owned_raw_mode(body_raises):
    output = _run_conpty(
        f"""
        import ctypes
        import msvcrt
        import sys
        import pytatui as rt

        def input_mode():
            mode = ctypes.c_ulong()
            handle = ctypes.c_void_p(msvcrt.get_osfhandle(sys.stdin.fileno()))
            if not ctypes.windll.kernel32.GetConsoleMode(handle, ctypes.byref(mode)):
                raise ctypes.WinError()
            return mode.value

        rt.enable_raw_mode()
        try:
            raw_mode = input_mode()
            assert rt.is_raw_mode_enabled()
            try:
                with rt.Terminal():
                    assert rt.is_raw_mode_enabled()
                    assert input_mode() == raw_mode
                    if {body_raises}:
                        raise ValueError("terminal body failed")
            except ValueError as error:
                assert {body_raises} and str(error) == "terminal body failed"
            else:
                assert not {body_raises}, "body exception was swallowed"
            assert rt.is_raw_mode_enabled(), "Terminal disabled caller-owned raw mode"
            assert input_mode() == raw_mode
        finally:
            rt.disable_raw_mode()
        assert not rt.is_raw_mode_enabled()
        print("CALLER-RAW-PRESERVED", flush=True)
        """
    )
    assert "CALLER-RAW-PRESERVED" in output


@pytest.mark.parametrize("prompt_name", ["prompt_text", "prompt_password"])
def test_prompts_preserve_caller_owned_raw_mode(prompt_name):
    label = f"CONPTY-{prompt_name.upper()}"
    output = _run_conpty(
        f"""
        import ctypes
        import msvcrt
        import sys
        import pytatui as rt

        def input_mode():
            mode = ctypes.c_ulong()
            handle = ctypes.c_void_p(msvcrt.get_osfhandle(sys.stdin.fileno()))
            if not ctypes.windll.kernel32.GetConsoleMode(handle, ctypes.byref(mode)):
                raise ctypes.WinError()
            return mode.value

        label = {label!r}
        rt.enable_raw_mode()
        try:
            raw_mode = input_mode()
            assert rt.is_raw_mode_enabled()
            result = getattr(rt, {prompt_name!r})(label)
            assert result == "", ("prompt did not submit", result)
            print("PROMPT-SUBMITTED", flush=True)
            assert rt.is_raw_mode_enabled(), "prompt disabled caller-owned raw mode"
            assert input_mode() == raw_mode, "prompt changed the caller's console input mode"
        finally:
            rt.disable_raw_mode()
        assert not rt.is_raw_mode_enabled()
        print("PROMPT-RAW-PRESERVED", flush=True)
        """,
        actions=((label, lambda terminal: terminal.write("\r")),),
        timeout=20,
    )
    assert label in output
    assert "PROMPT-SUBMITTED" in output
    assert "PROMPT-RAW-PRESERVED" in output


def test_harness_terminates_a_stuck_terminal_child():
    children = []
    with pytest.raises(pytest.fail.Exception, match="ConPTY child timed out"):
        _run_conpty(
            """
            import time
            import pytatui as rt

            with rt.Terminal():
                print("HANG-READY", flush=True)
                time.sleep(60)
            """,
            actions=(("HANG-READY", children.append),),
            timeout=5,
        )
    assert len(children) == 1
    assert not children[0].isalive()
