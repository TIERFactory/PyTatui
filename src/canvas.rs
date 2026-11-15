//! Canvas and map widgets.
//!
//! `Canvas` collects shapes and renders them through ratatui's canvas widget.
//! Shapes can be added either imperatively (`draw_line` / `draw_point` /
//! `draw_rect`) or declaratively with the shape value objects (`Circle`,
//! `Rectangle`, `Points`, `FilledLine`, `CanvasLine`, `Label`) through
//! `Canvas.draw` or from a `Canvas.paint` callback that receives a `Painter`.
//! `Map` renders a world map.
//!
//! The Python-side `paint` callback receives a [`Painter`] that records the
//! operations (`draw`, `paint`, `layer`, `print`, `marker`) and replays them
//! onto the real [`Context`] once the callback returns; this is what makes a
//! live, borrowed upstream `Context` safe to expose to Python.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard};

use pyo3::PyTraverseError;
use pyo3::exceptions::PyTypeError;
use pyo3::gc::PyVisit;
use pyo3::prelude::*;
use pyo3::types::PyAny;
use ratatui::Frame as RFrame;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Color as RColor,
    symbols::Marker as RMarker,
    text::Line as RTextLine,
    widgets::{
        Widget,
        canvas::{
            Canvas as RCanvas, Circle as RCircle, Context as RContext, FilledLine as RFilledLine,
            Line as RShapeLine, Map as RMap, MapResolution as RMapResolution,
            Painter as RShapePainter, Points as RPoints, Rectangle as RRectangle, Shape as RShape,
        },
    },
};

use crate::chart::Marker;
use crate::style::{Color, Style};
use crate::text::{Line, Span};
use crate::widgets::Block;

/// Convert Python text to an owned ratatui line without discarding styling.
pub(crate) fn line_from_py(value: &Bound<'_, PyAny>) -> PyResult<RTextLine<'static>> {
    if let Ok(text) = value.extract::<String>() {
        return Ok(RTextLine::raw(text));
    }
    if let Ok(line) = value.extract::<Line>() {
        return Ok(line.to_ratatui());
    }
    if let Ok(span) = value.extract::<Span>() {
        return Ok(RTextLine::from(span.to_ratatui()));
    }
    Err(PyTypeError::new_err("expected a str, Line, or Span"))
}

fn styled_line(value: &Bound<'_, PyAny>, style: Option<&Style>) -> PyResult<RTextLine<'static>> {
    let line = line_from_py(value)?;
    Ok(match style {
        Some(style) => line.patch_style(style.inner),
        None => line,
    })
}

// ─── internal shape representation ───────────────────────────────────────────

#[derive(Debug)]
struct ShapeCallback(Py<PyAny>);

impl Clone for ShapeCallback {
    fn clone(&self) -> Self {
        // Each traversed shape must own a corresponding Python reference.
        Python::attach(|py| Self(self.0.clone_ref(py)))
    }
}

/// One drawable canvas primitive in canvas (`f64`) coordinates.
#[derive(Clone, Debug)]
enum Shape {
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: RColor,
    },
    Point {
        x: f64,
        y: f64,
        color: RColor,
    },
    Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        color: RColor,
    },
    Circle {
        x: f64,
        y: f64,
        radius: f64,
        color: RColor,
    },
    Points {
        coords: Vec<(f64, f64)>,
        color: RColor,
    },
    FilledLine {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        fill_to_y: f64,
        color: RColor,
    },
    Map {
        resolution: RMapResolution,
        color: RColor,
    },
    Label {
        x: f64,
        y: f64,
        text: String,
        style: Option<Style>,
    },
    RichLabel {
        x: f64,
        y: f64,
        line: RTextLine<'static>,
    },
    Custom(ShapeCallback),
}

/// Draw (or print) one shape onto the upstream canvas context.
fn draw_shape(ctx: &mut RContext<'_>, shape: &Shape) {
    match shape {
        Shape::Line {
            x1,
            y1,
            x2,
            y2,
            color,
        } => ctx.draw(&RShapeLine {
            x1: *x1,
            y1: *y1,
            x2: *x2,
            y2: *y2,
            color: *color,
        }),
        Shape::Point { x, y, color } => ctx.draw(&RPoints {
            coords: &[(*x, *y)],
            color: *color,
        }),
        Shape::Rect {
            x,
            y,
            width,
            height,
            color,
        } => ctx.draw(&RRectangle {
            x: *x,
            y: *y,
            width: *width,
            height: *height,
            color: *color,
        }),
        Shape::Circle {
            x,
            y,
            radius,
            color,
        } => ctx.draw(&RCircle {
            x: *x,
            y: *y,
            radius: *radius,
            color: *color,
        }),
        Shape::Points { coords, color } => ctx.draw(&RPoints {
            coords: coords.as_slice(),
            color: *color,
        }),
        Shape::FilledLine {
            x1,
            y1,
            x2,
            y2,
            fill_to_y,
            color,
        } => ctx.draw(&RFilledLine {
            x1: *x1,
            y1: *y1,
            x2: *x2,
            y2: *y2,
            fill_to_y: *fill_to_y,
            color: *color,
        }),
        Shape::Map { resolution, color } => ctx.draw(&RMap {
            resolution: *resolution,
            color: *color,
        }),
        Shape::Label { x, y, text, style } => {
            let line = match style {
                Some(style) => RTextLine::styled(text.clone(), style.inner),
                None => RTextLine::raw(text.clone()),
            };
            ctx.print(*x, *y, line);
        }
        Shape::RichLabel { x, y, line } => ctx.print(*x, *y, line.clone()),
        Shape::Custom(_) => unreachable!("custom shapes are expanded before replay"),
    }
}

// ─── recorded painter operations ─────────────────────────────────────────────

/// A canvas operation recorded from Python and replayed onto the live context.
#[derive(Clone, Debug)]
enum Op {
    Draw(Shape),
    Paint {
        x: usize,
        y: usize,
        color: RColor,
    },
    Layer,
    Marker(RMarker),
    Print {
        x: f64,
        y: f64,
        line: RTextLine<'static>,
    },
}

struct PaintPoint {
    x: usize,
    y: usize,
    color: RColor,
}

impl RShape for PaintPoint {
    fn draw(&self, painter: &mut RShapePainter<'_, '_>) {
        painter.paint(self.x, self.y, self.color);
    }
}

/// Replay recorded operations onto the upstream canvas context, in order.
fn replay_ops(ctx: &mut RContext<'_>, ops: Vec<Op>) {
    for op in ops {
        match op {
            Op::Draw(shape) => draw_shape(ctx, &shape),
            Op::Paint { x, y, color } => ctx.draw(&PaintPoint { x, y, color }),
            Op::Layer => ctx.layer(),
            Op::Marker(marker) => ctx.marker(marker),
            Op::Print { x, y, line } => ctx.print(x, y, line),
        }
    }
}

/// The grid resolution (in dots) of a marker for a canvas of `width` x `height`
/// terminal cells. Mirrors ratatui's internal marker-to-grid mapping.
fn marker_resolution(marker: RMarker, width: u16, height: u16) -> (f64, f64) {
    let width = f64::from(width);
    let height = f64::from(height);
    match marker {
        RMarker::Braille | RMarker::Octant => (width * 2.0, height * 4.0),
        RMarker::HalfBlock => (width, height * 2.0),
        RMarker::Quadrant => (width * 2.0, height * 2.0),
        RMarker::Sextant => (width * 2.0, height * 3.0),
        _ => (width, height),
    }
}

/// The recording back-end shared by [`Painter`] and [`Context`].
#[derive(Clone, Debug)]
struct Recorder {
    state: Arc<Mutex<RecorderState>>,
    width: u16,
    height: u16,
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
}

#[derive(Debug)]
struct RecorderState {
    ops: Vec<Op>,
    marker: RMarker,
}

impl Recorder {
    fn new(
        width: u16,
        height: u16,
        x_bounds: [f64; 2],
        y_bounds: [f64; 2],
        marker: RMarker,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(RecorderState {
                ops: Vec::new(),
                marker,
            })),
            width,
            height,
            x_bounds,
            y_bounds,
        }
    }

    fn build(
        width: u16,
        height: u16,
        x_bounds: Option<[f64; 2]>,
        y_bounds: Option<[f64; 2]>,
        marker: Option<Marker>,
    ) -> Self {
        Self::new(
            width,
            height,
            x_bounds.unwrap_or([0.0, f64::from(width.max(1))]),
            y_bounds.unwrap_or([0.0, f64::from(height.max(1))]),
            marker.map_or(RMarker::Braille, |marker| marker.to_ratatui()),
        )
    }

    fn lock_state(&self) -> MutexGuard<'_, RecorderState> {
        match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn push(&self, op: Op) {
        self.lock_state().ops.push(op);
    }

    fn take(&self) -> Vec<Op> {
        std::mem::take(&mut self.lock_state().ops)
    }

    /// Convert canvas coordinates to grid coordinates (upstream `Painter::get_point`).
    fn get_point(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        let [left, right] = self.x_bounds;
        let [bottom, top] = self.y_bounds;
        if x < left || x > right || y < bottom || y > top {
            return None;
        }
        let width = right - left;
        let height = top - bottom;
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        let resolution = marker_resolution(self.lock_state().marker, self.width, self.height);
        let grid_x = ((x - left) * (resolution.0 - 1.0) / width).round() as usize;
        let grid_y = ((top - y) * (resolution.1 - 1.0) / height).round() as usize;
        Some((grid_x, grid_y))
    }

    fn set_marker(&self, marker: RMarker) {
        let mut state = self.lock_state();
        state.marker = marker;
        state.ops.push(Op::Marker(marker));
    }

    fn draw(&self, shape: Shape) -> PyResult<()> {
        match shape {
            Shape::Custom(callback) => run_paint_callback(&callback.0, self),
            shape => {
                self.push(Op::Draw(shape));
                Ok(())
            }
        }
    }
}

// ─── shape objects ───────────────────────────────────────────────────────────

/// A circle drawn on a [`Canvas`] (upstream `widgets::canvas::Circle`).
///
/// ```python
/// from pytatui import Canvas, Circle, Color
///
/// canvas = Canvas(40, 20)
/// canvas.draw(Circle(10.0, 10.0, 5.0, Color.red()))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Circle {
    pub(crate) inner: RCircle,
}

impl Circle {
    fn to_shape(&self) -> Shape {
        Shape::Circle {
            x: self.inner.x,
            y: self.inner.y,
            radius: self.inner.radius,
            color: self.inner.color,
        }
    }
}

#[pymethods]
impl Circle {
    /// Create a circle with the given centre, radius and colour.
    #[new]
    #[pyo3(signature = (x, y, radius, color=None))]
    pub fn new(x: f64, y: f64, radius: f64, color: Option<Color>) -> Self {
        Self {
            inner: RCircle {
                x,
                y,
                radius,
                color: color.map_or(RColor::White, |color| color.inner),
            },
        }
    }

    /// The `x` coordinate of the centre.
    #[getter]
    pub fn x(&self) -> f64 {
        self.inner.x
    }

    /// The `y` coordinate of the centre.
    #[getter]
    pub fn y(&self) -> f64 {
        self.inner.y
    }

    /// The radius of the circle.
    #[getter]
    pub fn radius(&self) -> f64 {
        self.inner.radius
    }

    /// The colour of the circle.
    #[getter]
    pub fn color(&self) -> Color {
        Color {
            inner: self.inner.color,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Circle(x={}, y={}, radius={}, color={:?})",
            self.inner.x, self.inner.y, self.inner.radius, self.inner.color
        )
    }
}

/// A rectangle drawn on a [`Canvas`] (upstream `widgets::canvas::Rectangle`).
///
/// The rectangle is positioned from its bottom-left corner in canvas
/// coordinates.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Rectangle {
    pub(crate) inner: RRectangle,
}

impl Rectangle {
    fn to_shape(&self) -> Shape {
        Shape::Rect {
            x: self.inner.x,
            y: self.inner.y,
            width: self.inner.width,
            height: self.inner.height,
            color: self.inner.color,
        }
    }
}

#[pymethods]
impl Rectangle {
    /// Create a rectangle at `(x, y)` with the given size and colour.
    #[new]
    #[pyo3(signature = (x, y, width, height, color=None))]
    pub fn new(x: f64, y: f64, width: f64, height: f64, color: Option<Color>) -> Self {
        Self {
            inner: RRectangle {
                x,
                y,
                width,
                height,
                color: color.map_or(RColor::White, |color| color.inner),
            },
        }
    }

    /// The `x` position of the bottom-left corner.
    #[getter]
    pub fn x(&self) -> f64 {
        self.inner.x
    }

    /// The `y` position of the bottom-left corner.
    #[getter]
    pub fn y(&self) -> f64 {
        self.inner.y
    }

    /// The width of the rectangle.
    #[getter]
    pub fn width(&self) -> f64 {
        self.inner.width
    }

    /// The height of the rectangle.
    #[getter]
    pub fn height(&self) -> f64 {
        self.inner.height
    }

    /// The colour of the rectangle.
    #[getter]
    pub fn color(&self) -> Color {
        Color {
            inner: self.inner.color,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Rectangle(x={}, y={}, width={}, height={}, color={:?})",
            self.inner.x, self.inner.y, self.inner.width, self.inner.height, self.inner.color
        )
    }
}

/// A line drawn on a [`Canvas`] (upstream `widgets::canvas::Line`).
///
/// Named `CanvasLine` on the Python side to avoid clashing with the text
/// [`crate::text::Line`] class.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct CanvasLine {
    pub(crate) inner: RShapeLine,
}

impl CanvasLine {
    fn to_shape(&self) -> Shape {
        Shape::Line {
            x1: self.inner.x1,
            y1: self.inner.y1,
            x2: self.inner.x2,
            y2: self.inner.y2,
            color: self.inner.color,
        }
    }
}

#[pymethods]
impl CanvasLine {
    /// Create a line from `(x1, y1)` to `(x2, y2)` with the given colour.
    #[new]
    #[pyo3(signature = (x1, y1, x2, y2, color=None))]
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64, color: Option<Color>) -> Self {
        Self {
            inner: RShapeLine {
                x1,
                y1,
                x2,
                y2,
                color: color.map_or(RColor::White, |color| color.inner),
            },
        }
    }

    /// `x` of the starting point.
    #[getter]
    pub fn x1(&self) -> f64 {
        self.inner.x1
    }

    /// `y` of the starting point.
    #[getter]
    pub fn y1(&self) -> f64 {
        self.inner.y1
    }

    /// `x` of the ending point.
    #[getter]
    pub fn x2(&self) -> f64 {
        self.inner.x2
    }

    /// `y` of the ending point.
    #[getter]
    pub fn y2(&self) -> f64 {
        self.inner.y2
    }

    /// The colour of the line.
    #[getter]
    pub fn color(&self) -> Color {
        Color {
            inner: self.inner.color,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "CanvasLine(x1={}, y1={}, x2={}, y2={}, color={:?})",
            self.inner.x1, self.inner.y1, self.inner.x2, self.inner.y2, self.inner.color
        )
    }
}

/// A filled line drawn on a [`Canvas`] (upstream `widgets::canvas::FilledLine`).
///
/// The area between the line and `fill_to_y` is filled, which is useful for
/// area charts.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct FilledLine {
    pub(crate) inner: RFilledLine,
}

impl FilledLine {
    fn to_shape(&self) -> Shape {
        Shape::FilledLine {
            x1: self.inner.x1,
            y1: self.inner.y1,
            x2: self.inner.x2,
            y2: self.inner.y2,
            fill_to_y: self.inner.fill_to_y,
            color: self.inner.color,
        }
    }
}

#[pymethods]
impl FilledLine {
    /// Create a filled line from `(x1, y1)` to `(x2, y2)` filling to `fill_to_y`.
    #[new]
    #[pyo3(signature = (x1, y1, x2, y2, fill_to_y, color=None))]
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64, fill_to_y: f64, color: Option<Color>) -> Self {
        Self {
            inner: RFilledLine {
                x1,
                y1,
                x2,
                y2,
                fill_to_y,
                color: color.map_or(RColor::White, |color| color.inner),
            },
        }
    }

    /// `x` of the starting point.
    #[getter]
    pub fn x1(&self) -> f64 {
        self.inner.x1
    }

    /// `y` of the starting point.
    #[getter]
    pub fn y1(&self) -> f64 {
        self.inner.y1
    }

    /// `x` of the ending point.
    #[getter]
    pub fn x2(&self) -> f64 {
        self.inner.x2
    }

    /// `y` of the ending point.
    #[getter]
    pub fn y2(&self) -> f64 {
        self.inner.y2
    }

    /// The `y` coordinate the area is filled to.
    #[getter]
    pub fn fill_to_y(&self) -> f64 {
        self.inner.fill_to_y
    }

    /// The colour of the line and the filled area.
    #[getter]
    pub fn color(&self) -> Color {
        Color {
            inner: self.inner.color,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "FilledLine(x1={}, y1={}, x2={}, y2={}, fill_to_y={}, color={:?})",
            self.inner.x1,
            self.inner.y1,
            self.inner.x2,
            self.inner.y2,
            self.inner.fill_to_y,
            self.inner.color
        )
    }
}

/// A scatter of points drawn on a [`Canvas`] (upstream `widgets::canvas::Points`).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Points {
    pub(crate) coords: Vec<(f64, f64)>,
    pub(crate) color: RColor,
}

impl Points {
    fn to_shape(&self) -> Shape {
        Shape::Points {
            coords: self.coords.clone(),
            color: self.color,
        }
    }
}

#[pymethods]
impl Points {
    /// Create a group of points with the given `(x, y)` coordinates and colour.
    #[new]
    #[pyo3(signature = (coords, color=None))]
    pub fn new(coords: Vec<(f64, f64)>, color: Option<Color>) -> Self {
        Self {
            coords,
            color: color.map_or(RColor::White, |color| color.inner),
        }
    }

    /// The `(x, y)` coordinates to draw.
    #[getter]
    pub fn coords(&self) -> Vec<(f64, f64)> {
        self.coords.clone()
    }

    /// The colour of the points.
    #[getter]
    pub fn color(&self) -> Color {
        Color { inner: self.color }
    }

    fn __repr__(&self) -> String {
        format!("Points(coords={:?}, color={:?})", self.coords, self.color)
    }
}

/// A text label printed on a [`Canvas`] (upstream `widgets::canvas::Label`).
///
/// Labels are always printed on top of the canvas, independently of layers.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Label {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) text: String,
    line: Option<RTextLine<'static>>,
    pub(crate) style: Option<Style>,
}

impl Label {
    fn to_shape(&self) -> Shape {
        match &self.line {
            Some(line) => Shape::RichLabel {
                x: self.x,
                y: self.y,
                line: line.clone(),
            },
            None => Shape::Label {
                x: self.x,
                y: self.y,
                text: self.text.clone(),
                style: self.style.clone(),
            },
        }
    }
}

#[pymethods]
impl Label {
    /// Create a label at `(x, y)` from a string, `Line`, or `Span`.
    #[new]
    #[pyo3(signature = (x, y, text, style=None))]
    pub fn new(x: f64, y: f64, text: &Bound<'_, PyAny>, style: Option<Style>) -> PyResult<Self> {
        let line = styled_line(text, style.as_ref())?;
        let plain_text = text.extract::<String>().ok();
        Ok(Self {
            x,
            y,
            text: plain_text.clone().unwrap_or_else(|| line.to_string()),
            line: plain_text.is_none().then_some(line),
            style,
        })
    }

    /// The `x` coordinate of the label.
    #[getter]
    pub fn x(&self) -> f64 {
        self.x
    }

    /// The `y` coordinate of the label.
    #[getter]
    pub fn y(&self) -> f64 {
        self.y
    }

    /// The label text as a string, without styling.
    #[getter]
    pub fn text(&self) -> String {
        self.text.clone()
    }

    /// The optional style of the label.
    #[getter]
    pub fn style(&self) -> Option<Style> {
        self.style.clone()
    }

    fn __repr__(&self) -> String {
        format!("Label(x={}, y={}, text={:?})", self.x, self.y, self.text)
    }
}

/// Extract one of the canvas shape classes into the internal shape enum.
fn parse_shape(shape: &Bound<'_, PyAny>) -> PyResult<Shape> {
    if let Ok(circle) = shape.extract::<PyRef<'_, Circle>>() {
        return Ok(circle.to_shape());
    }
    if let Ok(rectangle) = shape.extract::<PyRef<'_, Rectangle>>() {
        return Ok(rectangle.to_shape());
    }
    if let Ok(line) = shape.extract::<PyRef<'_, CanvasLine>>() {
        return Ok(line.to_shape());
    }
    if let Ok(filled_line) = shape.extract::<PyRef<'_, FilledLine>>() {
        return Ok(filled_line.to_shape());
    }
    if let Ok(points) = shape.extract::<PyRef<'_, Points>>() {
        return Ok(points.to_shape());
    }
    if let Ok(label) = shape.extract::<PyRef<'_, Label>>() {
        return Ok(label.to_shape());
    }
    if let Ok(map) = shape.extract::<PyRef<'_, Map>>() {
        return Ok(Shape::Map {
            resolution: map.resolution.to_ratatui(),
            color: map.color,
        });
    }
    if shape.is_callable() {
        return Ok(Shape::Custom(ShapeCallback(shape.clone().unbind())));
    }
    if shape.hasattr("draw")? {
        let draw = shape.getattr("draw")?;
        if draw.is_callable() {
            return Ok(Shape::Custom(ShapeCallback(draw.unbind())));
        }
    }
    let name = shape
        .get_type()
        .qualname()
        .map(|name| name.to_string())
        .unwrap_or_else(|_| "object".to_string());
    Err(PyTypeError::new_err(format!(
        "expected a canvas shape or a callable taking a Painter, got {name}"
    )))
}

// ─── Painter / Context ───────────────────────────────────────────────────────

/// Records canvas drawing operations; passed to `Canvas.paint` callables.
///
/// Mirrors `widgets::canvas::Painter`: `get_point` converts canvas coordinates
/// to grid coordinates and `paint` paints a single grid cell. The additional
/// `draw` / `layer` / `print` / `marker` methods mirror `Context` so that a
/// `paint` callback can build arbitrary drawings.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Painter {
    recorder: Recorder,
}

#[pymethods]
impl Painter {
    /// Create a detached painter with explicit canvas bounds.
    ///
    /// Painters received from `Canvas.paint` are configured automatically; a
    /// standalone painter is only useful for coordinate conversion and for
    /// recording operations.
    #[new]
    #[pyo3(signature = (width, height, x_bounds=None, y_bounds=None, marker=None))]
    pub fn new(
        width: u16,
        height: u16,
        x_bounds: Option<[f64; 2]>,
        y_bounds: Option<[f64; 2]>,
        marker: Option<Marker>,
    ) -> Self {
        Self {
            recorder: Recorder::build(width, height, x_bounds, y_bounds, marker),
        }
    }

    /// Convert `(x, y)` canvas coordinates to a grid point.
    ///
    /// Returns `None` when the point is outside the canvas bounds.
    pub fn get_point(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        self.recorder.get_point(x, y)
    }

    /// Paint a single cell of the grid (grid coordinates, not canvas coordinates).
    pub fn paint(&self, x: usize, y: usize, color: &Color) {
        self.recorder.push(Op::Paint {
            x,
            y,
            color: color.inner,
        });
    }

    /// The canvas coordinate bounds as `(x_bounds, y_bounds)`.
    pub fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        (self.recorder.x_bounds, self.recorder.y_bounds)
    }

    /// Width of the canvas in terminal cells.
    #[getter]
    pub fn width(&self) -> u16 {
        self.recorder.width
    }

    /// Height of the canvas in terminal cells.
    #[getter]
    pub fn height(&self) -> u16 {
        self.recorder.height
    }

    /// Draw a built-in shape, callable, or object with `draw(painter)`.
    pub fn draw(&self, shape: &Bound<'_, PyAny>) -> PyResult<()> {
        self.recorder.draw(parse_shape(shape)?)
    }

    /// Save the current grid as a layer and start a new one.
    pub fn layer(&self) {
        self.recorder.push(Op::Layer);
    }

    /// Change the marker used to paint shapes.
    pub fn marker(&mut self, marker: Marker) {
        self.recorder.set_marker(marker.to_ratatui());
    }

    /// Print text on the canvas at `(x, y)` in canvas coordinates.
    #[pyo3(signature = (x, y, text, style=None))]
    pub fn print(
        &self,
        x: f64,
        y: f64,
        text: &Bound<'_, PyAny>,
        style: Option<Style>,
    ) -> PyResult<()> {
        self.recorder.push(Op::Print {
            x,
            y,
            line: styled_line(text, style.as_ref())?,
        });
        Ok(())
    }

    /// A [`Context`] view sharing this painter's operations.
    pub fn context(&self) -> Context {
        Context {
            recorder: self.recorder.clone(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Painter(width={}, height={}, marker={:?})",
            self.recorder.width,
            self.recorder.height,
            self.recorder.lock_state().marker
        )
    }
}

/// Canvas drawing context (upstream `widgets::canvas::Context`).
///
/// Holds the canvas bounds, marker and the recorded operations; use
/// `painter()` to get a [`Painter`] view over the same operations.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Context {
    recorder: Recorder,
}

#[pymethods]
impl Context {
    /// Create a context for a `width` x `height` canvas.
    #[new]
    #[pyo3(signature = (width, height, x_bounds=None, y_bounds=None, marker=None))]
    pub fn new(
        width: u16,
        height: u16,
        x_bounds: Option<[f64; 2]>,
        y_bounds: Option<[f64; 2]>,
        marker: Option<Marker>,
    ) -> Self {
        Self {
            recorder: Recorder::build(width, height, x_bounds, y_bounds, marker),
        }
    }

    /// Width of the canvas in terminal cells.
    #[getter]
    pub fn width(&self) -> u16 {
        self.recorder.width
    }

    /// Height of the canvas in terminal cells.
    #[getter]
    pub fn height(&self) -> u16 {
        self.recorder.height
    }

    /// The canvas `x` bounds as `[left, right]`.
    #[getter]
    pub fn x_bounds(&self) -> [f64; 2] {
        self.recorder.x_bounds
    }

    /// The canvas `y` bounds as `[bottom, top]`.
    #[getter]
    pub fn y_bounds(&self) -> [f64; 2] {
        self.recorder.y_bounds
    }

    /// Change the marker used to paint shapes.
    pub fn marker(&mut self, marker: Marker) {
        self.recorder.set_marker(marker.to_ratatui());
    }

    /// Draw a built-in shape, callable, or object with `draw(painter)`.
    pub fn draw(&self, shape: &Bound<'_, PyAny>) -> PyResult<()> {
        self.recorder.draw(parse_shape(shape)?)
    }

    /// Save the current grid as a layer and start a new one.
    pub fn layer(&self) {
        self.recorder.push(Op::Layer);
    }

    /// Print text on the canvas at `(x, y)` in canvas coordinates.
    #[pyo3(signature = (x, y, text, style=None))]
    pub fn print(
        &self,
        x: f64,
        y: f64,
        text: &Bound<'_, PyAny>,
        style: Option<Style>,
    ) -> PyResult<()> {
        self.recorder.push(Op::Print {
            x,
            y,
            line: styled_line(text, style.as_ref())?,
        });
        Ok(())
    }

    /// A [`Painter`] view sharing this context's operations.
    pub fn painter(&self) -> Painter {
        Painter {
            recorder: self.recorder.clone(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Context(width={}, height={}, marker={:?})",
            self.recorder.width,
            self.recorder.height,
            self.recorder.lock_state().marker
        )
    }
}

// ─── Canvas widget ───────────────────────────────────────────────────────────

/// A drawable canvas: collect shapes, then render with `frame.render_widget`.
///
/// ```python
/// from pytatui import Canvas, Circle, Color, Marker
///
/// canvas = Canvas(40, 20).marker(Marker.Braille).paint(
///     lambda painter: painter.draw(Circle(20.0, 10.0, 3.0, Color.cyan()))
/// )
/// canvas.draw(Circle(10.0, 10.0, 5.0, Color.red()))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Debug)]
pub struct Canvas {
    width: u16,
    height: u16,
    bounds_x: Option<[f64; 2]>,
    bounds_y: Option<[f64; 2]>,
    shapes: Vec<Shape>,
    block: Option<Block>,
    background_color: RColor,
    marker: RMarker,
    paint_func: Option<Py<PyAny>>,
}

// `Py<T>` does not implement `Clone` in PyO3 0.28 (a GIL token is required), so
// the canvas copy constructor clones the callback reference explicitly.
impl Clone for Canvas {
    fn clone(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            bounds_x: self.bounds_x,
            bounds_y: self.bounds_y,
            shapes: self.shapes.clone(),
            block: self.block.clone(),
            background_color: self.background_color,
            marker: self.marker,
            paint_func: self
                .paint_func
                .as_ref()
                .map(|callable| Python::attach(|py| callable.clone_ref(py))),
        }
    }
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            bounds_x: None,
            bounds_y: None,
            shapes: Vec::new(),
            block: None,
            background_color: RColor::Reset,
            marker: RMarker::Braille,
            paint_func: None,
        }
    }
}

impl Canvas {
    fn effective_x_bounds(&self) -> [f64; 2] {
        self.bounds_x.unwrap_or([0.0, f64::from(self.width.max(1))])
    }

    fn effective_y_bounds(&self) -> [f64; 2] {
        self.bounds_y
            .unwrap_or([0.0, f64::from(self.height.max(1))])
    }

    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: Rect) -> PyResult<()> {
        render_canvas(self, area, frame.buffer_mut())
    }
}

/// Render `canvas` into `area`, additionally rendering its block and replaying
/// any `paint` callback. Python callback errors are propagated.
fn render_canvas(canvas: &Canvas, area: Rect, buf: &mut Buffer) -> PyResult<()> {
    let mut canvas_area = area;
    if let Some(block) = &canvas.block {
        let block = block.to_ratatui();
        Widget::render(&block, area, buf);
        canvas_area = block.inner(area);
    }
    if canvas_area.is_empty() {
        return Ok(());
    }

    let error: RefCell<Option<PyErr>> = RefCell::new(None);
    RCanvas::default()
        .x_bounds(canvas.effective_x_bounds())
        .y_bounds(canvas.effective_y_bounds())
        .background_color(canvas.background_color)
        .marker(canvas.marker)
        .paint(|ctx| {
            let recorder = Recorder::new(
                canvas_area.width,
                canvas_area.height,
                canvas.effective_x_bounds(),
                canvas.effective_y_bounds(),
                canvas.marker,
            );
            for shape in &canvas.shapes {
                if let Shape::Custom(callback) = shape {
                    if let Err(callback_error) = run_paint_callback(&callback.0, &recorder) {
                        *error.borrow_mut() = Some(callback_error);
                        return;
                    }
                    replay_ops(ctx, recorder.take());
                } else {
                    draw_shape(ctx, shape);
                }
            }
            if let Some(callable) = &canvas.paint_func
                && let Err(callback_error) = run_paint_callback(callable, &recorder)
            {
                *error.borrow_mut() = Some(callback_error);
                return;
            }
            replay_ops(ctx, recorder.take());
        })
        .render(canvas_area, buf);

    match error.into_inner() {
        Some(callback_error) => Err(callback_error),
        None => Ok(()),
    }
}

/// Invoke a Python callback with a painter sharing the current recording.
fn run_paint_callback(callable: &Py<PyAny>, recorder: &Recorder) -> PyResult<()> {
    Python::attach(|py| {
        let painter = Py::new(
            py,
            Painter {
                recorder: recorder.clone(),
            },
        )?;
        callable.bind(py).call1((painter,))?;
        Ok(())
    })
}

impl Widget for &Canvas {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let _ = render_canvas(self, area, buf);
    }
}

#[pymethods]
impl Canvas {
    #[new]
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            ..Self::default()
        }
    }

    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        visit.call(&self.paint_func)?;
        for shape in &self.shapes {
            if let Shape::Custom(callback) = shape {
                visit.call(&callback.0)?;
            }
        }
        Ok(())
    }

    fn __clear__(&mut self) {
        drop(self.paint_func.take());
        self.shapes
            .retain(|shape| !matches!(shape, Shape::Custom(_)));
    }

    /// Wrap the canvas in a [`Block`].
    pub fn block(&self, block: Block) -> Self {
        let mut next = self.clone();
        next.block = Some(block);
        next
    }

    /// Set the horizontal range in canvas coordinates.
    pub fn x_bounds(&self, bounds: [f64; 2]) -> Self {
        let mut next = self.clone();
        next.bounds_x = Some(bounds);
        next
    }

    /// Set the vertical range in canvas coordinates.
    pub fn y_bounds(&self, bounds: [f64; 2]) -> Self {
        let mut next = self.clone();
        next.bounds_y = Some(bounds);
        next
    }

    /// Change the background colour of the entire canvas.
    pub fn background_color(&self, color: &Color) -> Self {
        let mut next = self.clone();
        next.background_color = color.inner;
        next
    }

    /// Change the marker (dot pattern) used to paint the shapes.
    pub fn marker(&self, marker: Marker) -> Self {
        let mut next = self.clone();
        next.marker = marker.to_ratatui();
        next
    }

    /// Set a Python callback invoked with a [`Painter`] on every render.
    ///
    /// Everything the callback draws is replayed onto the live canvas context.
    pub fn paint(&self, py: Python<'_>, callable: Py<PyAny>) -> PyResult<Self> {
        if !callable.bind(py).is_callable() {
            return Err(PyTypeError::new_err(
                "paint() expects a callable taking a Painter",
            ));
        }
        let mut next = self.clone();
        next.paint_func = Some(callable);
        Ok(next)
    }

    /// Draw a built-in shape or a Python callable / object with `draw(painter)`.
    /// Custom shapes are called on every render.
    pub fn draw(&mut self, shape: &Bound<'_, PyAny>) -> PyResult<()> {
        self.shapes.push(parse_shape(shape)?);
        Ok(())
    }

    /// Print a string, `Line`, or `Span` at `(x, y)`.
    #[pyo3(signature = (x, y, text, style=None))]
    pub fn print(
        &mut self,
        x: f64,
        y: f64,
        text: &Bound<'_, PyAny>,
        style: Option<Style>,
    ) -> PyResult<()> {
        self.shapes.push(Shape::RichLabel {
            x,
            y,
            line: styled_line(text, style.as_ref())?,
        });
        Ok(())
    }

    pub fn draw_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.shapes.push(Shape::Line {
            x1,
            y1,
            x2,
            y2,
            color: RColor::White,
        });
    }

    pub fn draw_point(&mut self, x: f64, y: f64) {
        self.shapes.push(Shape::Point {
            x,
            y,
            color: RColor::White,
        });
    }

    pub fn draw_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.shapes.push(Shape::Rect {
            x,
            y,
            width: w,
            height: h,
            color: RColor::White,
        });
    }

    pub fn clear(&mut self) {
        self.shapes.clear();
    }

    #[getter]
    pub fn len(&self) -> usize {
        self.shapes.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "Canvas(width={}, height={}, shapes={}, marker={:?})",
            self.width,
            self.height,
            self.shapes.len(),
            self.marker
        )
    }
}

// ─── Map ─────────────────────────────────────────────────────────────────────

/// Detail level of the world map.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum MapResolution {
    Low,
    High,
}

impl MapResolution {
    fn to_ratatui(&self) -> RMapResolution {
        match self {
            MapResolution::Low => RMapResolution::Low,
            MapResolution::High => RMapResolution::High,
        }
    }
}

/// A world map usable as a standalone widget or as a canvas shape.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Map {
    resolution: MapResolution,
    color: RColor,
}

impl Map {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: Rect) -> PyResult<()> {
        frame.render_widget(self, area);
        Ok(())
    }
}

#[pymethods]
impl Map {
    #[new]
    #[pyo3(signature = (resolution=None, color=None))]
    pub fn new(resolution: Option<MapResolution>, color: Option<Color>) -> Self {
        Self {
            resolution: resolution.unwrap_or(MapResolution::Low),
            color: color.map_or(RColor::White, |color| color.inner),
        }
    }

    pub fn resolution(&self, resolution: MapResolution) -> Self {
        Self {
            resolution,
            ..self.clone()
        }
    }

    pub fn color(&self, color: &Color) -> Self {
        Self {
            color: color.inner,
            ..self.clone()
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Map(resolution={:?}, color={:?})",
            self.resolution, self.color
        )
    }
}

impl Widget for &Map {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let resolution = self.resolution.to_ratatui();
        let marker = match resolution {
            RMapResolution::Low => RMarker::Dot,
            RMapResolution::High => RMarker::Braille,
        };
        RCanvas::default()
            .marker(marker)
            .x_bounds([-180.0, 180.0])
            .y_bounds([-90.0, 90.0])
            .paint(|ctx| {
                ctx.draw(&RMap {
                    resolution,
                    color: self.color,
                });
            })
            .render(area, buf);
    }
}

pub fn register_canvas(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Canvas>()?;
    m.add_class::<Map>()?;
    m.add_class::<MapResolution>()?;
    m.add_class::<Circle>()?;
    m.add_class::<Rectangle>()?;
    m.add_class::<CanvasLine>()?;
    m.add_class::<FilledLine>()?;
    m.add_class::<Points>()?;
    m.add_class::<Label>()?;
    m.add_class::<Painter>()?;
    m.add_class::<Context>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::widgets::Widget;

    fn render_lines(canvas: &Canvas, width: u16, height: u16) -> Vec<String> {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        Widget::render(canvas, area, &mut buffer);
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect()
    }

    #[test]
    fn keeps_imperative_shape_api() {
        let mut canvas = Canvas::new(100, 50);
        canvas.draw_line(0.0, 0.0, 10.0, 10.0);
        canvas.draw_point(10.0, 20.0);
        canvas.draw_rect(10.0, 10.0, 20.0, 20.0);
        assert_eq!(canvas.len(), 3);
        canvas.clear();
        assert_eq!(canvas.len(), 0);
    }

    #[test]
    fn renders_declarative_shapes() {
        let mut canvas = Canvas::new(10, 10);
        canvas.shapes.push(Shape::Circle {
            x: 5.0,
            y: 5.0,
            radius: 4.0,
            color: RColor::White,
        });
        canvas.shapes.push(Shape::Points {
            coords: vec![(1.0, 1.0), (2.0, 2.0), (8.0, 8.0)],
            color: RColor::Red,
        });
        canvas.shapes.push(Shape::FilledLine {
            x1: 0.0,
            y1: 0.0,
            x2: 10.0,
            y2: 10.0,
            fill_to_y: 0.0,
            color: RColor::Blue,
        });
        let lines = render_lines(&canvas, 10, 10);
        assert!(
            lines.iter().any(|line| line.chars().any(|ch| ch != ' ')),
            "expected painted cells, got {lines:?}"
        );
    }

    #[test]
    fn renders_with_custom_negative_bounds() {
        let mut canvas = Canvas::new(10, 10)
            .x_bounds([-10.0, 0.0])
            .y_bounds([-10.0, 0.0]);
        canvas.draw_point(-5.0, -5.0);
        let lines = render_lines(&canvas, 10, 10);
        assert!(lines.iter().any(|line| line.chars().any(|ch| ch != ' ')));
    }

    #[test]
    fn renders_labels_on_top() {
        let mut canvas = Canvas::new(20, 5);
        canvas.shapes.push(Shape::Label {
            x: 0.0,
            y: 0.0,
            text: "hi".to_string(),
            style: None,
        });
        let lines = render_lines(&canvas, 20, 5);
        assert!(
            lines.iter().any(|line| line.contains("hi")),
            "expected the label text, got {lines:?}"
        );
    }

    #[test]
    fn renders_block_around_canvas() {
        let canvas = Canvas::new(8, 3).block(crate::widgets::Block::new().bordered());
        let lines = render_lines(&canvas, 10, 5);
        assert!(
            lines[0].starts_with('┌') && lines[4].starts_with('└'),
            "expected a plain border, got {lines:?}"
        );
    }

    #[test]
    fn marker_resolution_matches_upstream() {
        assert_eq!(marker_resolution(RMarker::Braille, 10, 5), (20.0, 20.0));
        assert_eq!(marker_resolution(RMarker::Octant, 10, 5), (20.0, 20.0));
        assert_eq!(marker_resolution(RMarker::HalfBlock, 10, 5), (10.0, 10.0));
        assert_eq!(marker_resolution(RMarker::Quadrant, 10, 5), (20.0, 10.0));
        assert_eq!(marker_resolution(RMarker::Sextant, 10, 5), (20.0, 15.0));
        assert_eq!(marker_resolution(RMarker::Dot, 10, 5), (10.0, 5.0));
        assert_eq!(marker_resolution(RMarker::Custom('+'), 10, 5), (10.0, 5.0));
    }

    #[test]
    fn get_point_matches_upstream_doc_example() {
        let recorder = Recorder::new(2, 2, [1.0, 2.0], [0.0, 2.0], RMarker::Braille);
        assert_eq!(recorder.get_point(1.0, 0.0), Some((0, 7)));
        assert_eq!(recorder.get_point(1.5, 1.0), Some((2, 4)));
        assert_eq!(recorder.get_point(0.0, 0.0), None);
        assert_eq!(recorder.get_point(2.0, 2.0), Some((3, 0)));
        assert_eq!(recorder.get_point(1.0, 2.0), Some((0, 0)));
    }
}
