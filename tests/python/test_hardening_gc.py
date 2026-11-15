import gc
import subprocess
import sys
import weakref

import pytest
from pytatui import CalendarDate, Canvas, Color, Marker, Monthly, Style
from pytatui import (
    TestBackend as MemoryBackend,
)

KINDS = ("paint", "shape_callable", "shape_object", "monthly_callback", "monthly_object")


class Owner:
    def __init__(self, calls, broken=False):
        self.calls = calls
        self.broken = broken

    def paint(self, painter):
        if self.broken:
            raise ValueError("callback failed")
        if not self.calls:
            gc.collect()
        self.calls.append("paint")
        painter.paint(0, 0, Color.red())

    draw = paint

    def get_style(self, date):
        if self.broken:
            raise ValueError("callback failed")
        if not self.calls:
            gc.collect()
        self.calls.append(date.day)
        return Style().fg(Color.red())


def make_widget(owner, kind):
    if kind.startswith("monthly"):
        date = CalendarDate.from_ymd(2024, 3, 15)
        return Monthly(date, owner.get_style if kind == "monthly_callback" else owner)
    canvas = Canvas(2, 2).marker(Marker.Dot)
    if kind == "paint":
        return canvas.paint(owner.paint)
    canvas.draw(owner.paint if kind == "shape_callable" else owner)
    return canvas


def clone_widget(widget, kind):
    if kind.startswith("monthly"):
        return widget.show_month_header(Style())
    return widget.x_bounds((0, 2))


def render(widget):
    backend = MemoryBackend(21, 8)
    backend.draw(lambda frame: frame.render_widget(widget, frame.area))
    return backend.buffer


def assert_red_cell(buffer):
    assert any(buffer.get(x, y).fg == Color.red() for y in range(8) for x in range(21))


def test_canvas_paint_owner_cycle_is_collected():
    owner = Owner([])
    owner.canvas = Canvas(2, 2).paint(owner.paint)
    owner_ref = weakref.ref(owner)
    del owner
    gc.collect()
    assert owner_ref() is None


@pytest.mark.parametrize("kind", KINDS[1:])
def test_custom_shape_and_calendar_owner_cycles_are_collected(kind):
    owner = Owner([])
    owner.widget = make_widget(owner, kind)
    owner_ref = weakref.ref(owner)
    del owner
    gc.collect()
    assert owner_ref() is None


@pytest.mark.parametrize("kind", ("paint", "shape", "monthly"))
def test_callable_object_owner_cycles_are_collected(kind):
    class CallableOwner:
        def __call__(self, _value):
            return None

    owner = CallableOwner()
    if kind == "monthly":
        owner.widget = Monthly(CalendarDate.from_ymd(2024, 3, 15), owner)
    elif kind == "paint":
        owner.widget = Canvas(2, 2).paint(owner)
    else:
        owner.widget = Canvas(2, 2)
        owner.widget.draw(owner)
    owner_ref = weakref.ref(owner)
    del owner
    gc.collect()
    assert owner_ref() is None


def test_repeated_canvas_callbacks_are_each_owned_and_collectable():
    owner = Owner([])
    owner.canvas = Canvas(2, 2)
    callback = owner.paint
    owner.canvas.draw(callback)
    owner.canvas.draw(callback)
    owner.canvas = owner.canvas.paint(callback)
    owner_ref = weakref.ref(owner)
    del callback, owner
    gc.collect()
    assert owner_ref() is None


@pytest.mark.parametrize("kind", KINDS)
def test_widget_strongly_retains_and_runs_callback_without_cycle(kind):
    calls = []
    owner = Owner(calls)
    widget = make_widget(owner, kind)
    owner_ref = weakref.ref(owner)
    del owner

    gc.collect()
    assert owner_ref() is not None
    assert_red_cell(render(widget))
    assert calls

    del widget
    gc.collect()
    assert owner_ref() is None


def test_clearing_canvas_does_not_remove_shapes_from_its_clone():
    calls = []
    owner = Owner(calls)
    canvas = make_widget(owner, "shape_object")
    clone = clone_widget(canvas, "shape_object")
    canvas.clear()
    owner_ref = weakref.ref(owner)
    del owner

    gc.collect()
    assert owner_ref() is not None
    assert_red_cell(render(clone))
    assert calls

    del clone
    gc.collect()
    assert owner_ref() is None


def exercise_retained_clones(kind):
    calls = []
    owner = Owner(calls)
    owner.widget = make_widget(owner, kind)
    first = clone_widget(owner.widget, kind)
    second = clone_widget(owner.widget, kind)
    owner_ref = weakref.ref(owner)
    del owner

    gc.collect()
    assert owner_ref() is not None
    assert_red_cell(render(first))
    assert calls

    del first
    gc.collect()
    assert owner_ref() is not None
    before = len(calls)
    assert_red_cell(render(second))
    assert len(calls) > before

    del second
    gc.collect()
    assert owner_ref() is None


@pytest.mark.parametrize("kind", KINDS)
def test_retained_clones_keep_callbacks_alive_and_then_collect(kind):
    # An incorrectly traversed shared Python reference can crash the interpreter.
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import runpy, sys; runpy.run_path(sys.argv[1])"
            "['exercise_retained_clones'](sys.argv[2])",
            __file__,
            kind,
        ],
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("kind", KINDS)
@pytest.mark.parametrize("cloned", (False, True))
def test_callback_errors_propagate_without_preventing_collection(kind, cloned):
    owner = Owner([], broken=True)
    owner.widget = make_widget(owner, kind)
    widget = clone_widget(owner.widget, kind) if cloned else owner.widget
    owner_ref = weakref.ref(owner)
    with pytest.raises(ValueError, match="callback failed"):
        render(widget)
    del widget, owner
    gc.collect()
    assert owner_ref() is None
