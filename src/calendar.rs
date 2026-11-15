//! Python bindings for ratatui's built-in Calendar widget.
//!
//! Exposes:
//! - `CalendarDate`       — wraps `time::Date` (year/month/day)
//! - `CalendarEventStore` — HashMap-based `DateStyler` for marking events
//! - `Monthly`            — the monthly calendar widget
//!
//! Requires the `widget-calendar` feature on ratatui.
//! Also requires the `time` crate as a direct dependency.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard};

use pyo3::PyTraverseError;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::gc::PyVisit;
use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Rect as RRect;
use ratatui::style::Style as RStyle;
use ratatui::widgets::calendar::{
    CalendarEventStore as REventStore, DateStyler as RDateStyler, Monthly as RMonthly,
};
use time::{Date as TDate, Month as TMonth, OffsetDateTime};

use crate::style::Style;
use crate::widgets::Block;

// ─── CalendarDate ─────────────────────────────────────────────────────────────

/// A calendar date (year, month, day) used with the Monthly calendar widget.
///
/// ```python
/// from pytatui import CalendarDate
///
/// d = CalendarDate.from_ymd(2024, 3, 15)   # March 15, 2024
/// t = CalendarDate.today()                   # today's UTC date
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CalendarDate {
    pub(crate) inner: TDate,
}

#[pymethods]
impl CalendarDate {
    /// Construct a date from year, month (1-12), and day.
    ///
    /// Raises `ValueError` if the combination is invalid.
    #[staticmethod]
    pub fn from_ymd(year: i32, month: u8, day: u8) -> PyResult<Self> {
        let m = int_to_month(month)?;
        TDate::from_calendar_date(year, m, day)
            .map(|inner| Self { inner })
            .map_err(|e| PyValueError::new_err(format!("Invalid date: {e}")))
    }

    /// Today's date in UTC.
    #[staticmethod]
    pub fn today() -> Self {
        Self {
            inner: OffsetDateTime::now_utc().date(),
        }
    }

    /// Today's local date, falling back to UTC when the local offset is unavailable.
    #[staticmethod]
    pub fn today_local() -> Self {
        Self {
            inner: OffsetDateTime::now_local()
                .unwrap_or_else(|_| OffsetDateTime::now_utc())
                .date(),
        }
    }

    /// Year component.
    #[getter]
    pub fn year(&self) -> i32 {
        self.inner.year()
    }

    /// Month component (1-12).
    #[getter]
    pub fn month(&self) -> u8 {
        self.inner.month() as u8
    }

    /// Day component.
    #[getter]
    pub fn day(&self) -> u8 {
        self.inner.day()
    }

    fn __repr__(&self) -> String {
        format!(
            "CalendarDate({}-{:02}-{:02})",
            self.inner.year(),
            self.inner.month() as u8,
            self.inner.day()
        )
    }

    fn __str__(&self) -> String {
        format!(
            "{}-{:02}-{:02}",
            self.inner.year(),
            self.inner.month() as u8,
            self.inner.day()
        )
    }

    fn __eq__(&self, other: &CalendarDate) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h = DefaultHasher::new();
        self.inner.hash(&mut h);
        h.finish()
    }
}

fn int_to_month(m: u8) -> PyResult<TMonth> {
    match m {
        1 => Ok(TMonth::January),
        2 => Ok(TMonth::February),
        3 => Ok(TMonth::March),
        4 => Ok(TMonth::April),
        5 => Ok(TMonth::May),
        6 => Ok(TMonth::June),
        7 => Ok(TMonth::July),
        8 => Ok(TMonth::August),
        9 => Ok(TMonth::September),
        10 => Ok(TMonth::October),
        11 => Ok(TMonth::November),
        12 => Ok(TMonth::December),
        _ => Err(PyValueError::new_err(format!(
            "Month must be 1-12, got {m}"
        ))),
    }
}

// ─── CalendarEventStore ───────────────────────────────────────────────────────

/// A store for calendar events: maps dates to display styles.
///
/// A `Monthly` made with this store sees later edits on its next render.
///
/// ```python
/// from pytatui import CalendarDate, CalendarEventStore, Style, Color
///
/// store = CalendarEventStore()
/// store.add(CalendarDate.from_ymd(2024, 3, 15), Style().fg(Color.red()).bold())
/// store.add_today(Style().fg(Color.green()).bold())
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, Default)]
pub struct CalendarEventStore {
    inner: Arc<Mutex<REventStore>>,
}

impl CalendarEventStore {
    fn lock(&self) -> MutexGuard<'_, REventStore> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[pymethods]
impl CalendarEventStore {
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// Mark a date with a style.
    pub fn add(&mut self, date: &CalendarDate, style: &Style) {
        self.lock().add(date.inner, style.inner);
    }

    /// Remove an event, returning whether the date was present.
    pub fn remove(&mut self, date: &CalendarDate) -> bool {
        self.lock().0.remove(&date.inner).is_some()
    }

    /// Remove every event.
    pub fn clear(&mut self) {
        self.lock().0.clear();
    }

    /// List event dates and styles in date order.
    pub fn items(&self) -> Vec<(CalendarDate, Style)> {
        let mut items: Vec<_> = self
            .lock()
            .0
            .iter()
            .map(|(&date, &style)| (CalendarDate { inner: date }, Style { inner: style }))
            .collect();
        items.sort_by_key(|(date, _)| date.inner);
        items
    }

    fn __len__(&self) -> usize {
        self.lock().0.len()
    }

    /// Highlight today's date with the given style.
    pub fn add_today(&mut self, style: &Style) {
        self.add(&CalendarDate::today(), style);
    }

    /// Highlight today's local date, falling back to UTC if necessary.
    pub fn add_today_local(&mut self, style: &Style) {
        self.add(&CalendarDate::today_local(), style);
    }

    /// Return a new store with today's date styled.
    ///
    /// Uses local time when available, matching upstream; otherwise uses UTC.
    #[staticmethod]
    pub fn today(style: &Style) -> Self {
        let mut store = Self::new();
        store.add_today_local(style);
        store
    }

    /// Return a new store with today's UTC date styled.
    #[staticmethod]
    pub fn today_utc(style: &Style) -> Self {
        let mut store = Self::new();
        store.add_today(style);
        store
    }

    /// Return a new store with today highlighted in the given style.
    ///
    /// Legacy alias for [`today`](Self::today).
    #[staticmethod]
    pub fn today_highlighted(style: &Style) -> Self {
        Self::today(style)
    }

    /// Style configured for `date`, or the default style when it has no event.
    ///
    /// Convenience wrapper around the upstream `DateStyler` trait.
    pub fn get_style(&self, date: &CalendarDate) -> Style {
        Style {
            inner: RDateStyler::get_style(&*self.lock(), date.inner),
        }
    }

    fn __repr__(&self) -> String {
        format!("CalendarEventStore(<{} events>)", self.__len__())
    }
}

// ─── Monthly ──────────────────────────────────────────────────────────────────

#[derive(Debug)]
enum EventSource {
    Store(CalendarEventStore),
    Callback(Option<Py<PyAny>>),
}

impl Clone for EventSource {
    fn clone(&self) -> Self {
        match self {
            Self::Store(store) => Self::Store(store.clone()),
            // Each traversed calendar must own a corresponding Python reference.
            Self::Callback(callback) => Self::Callback(
                callback
                    .as_ref()
                    .map(|callback| Python::attach(|py| callback.clone_ref(py))),
            ),
        }
    }
}

enum ActiveStyler<'a> {
    Store(REventStore),
    Callback {
        callback: &'a Py<PyAny>,
        error: &'a RefCell<Option<PyErr>>,
    },
}

impl RDateStyler for ActiveStyler<'_> {
    fn get_style(&self, date: TDate) -> RStyle {
        match self {
            Self::Store(store) => store.get_style(date),
            Self::Callback { callback, error } => {
                if error.borrow().is_some() {
                    return RStyle::default();
                }
                let result = Python::attach(|py| {
                    let date = Py::new(py, CalendarDate { inner: date })?;
                    let style = callback
                        .bind(py)
                        .call1((date,))?
                        .extract::<Option<Style>>()?;
                    Ok(style.map_or_else(RStyle::default, |style| style.inner))
                });
                match result {
                    Ok(style) => style,
                    Err(err) => {
                        *error.borrow_mut() = Some(err);
                        RStyle::default()
                    }
                }
            }
        }
    }
}

/// Monthly calendar widget.
///
/// Displays a single calendar month with optional surrounding days, weekday
/// headers, a month/year header, and per-day event styling.
///
/// ```python
/// from pytatui import CalendarDate, CalendarEventStore, Monthly, Style, Color
///
/// today = CalendarDate.today()
/// store = CalendarEventStore.today_highlighted(Style().fg(Color.green()).bold())
///
/// calendar = (Monthly(today, store)
///     .show_month_header(Style().bold())
///     .show_weekdays_header(Style().italic())
///     .show_surrounding(Style().dim()))
///
/// # Render via frame.render_widget(calendar, area)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Monthly {
    display_date: CalendarDate,
    events: EventSource,
    block: Option<Block>,
    default_style: Option<Style>,
    show_surrounding: Option<Style>,
    show_month_header: Option<Style>,
    show_weekdays_header: Option<Style>,
}

impl Monthly {
    /// Build the underlying ratatui `Monthly` widget.
    fn to_ratatui<DS: RDateStyler>(&self, events: DS) -> RMonthly<'_, DS> {
        let mut w = RMonthly::new(self.display_date.inner, events);

        if let Some(ref s) = self.default_style {
            w = w.default_style(s.inner);
        }
        if let Some(ref s) = self.show_surrounding {
            w = w.show_surrounding(s.inner);
        }
        if let Some(ref s) = self.show_month_header {
            w = w.show_month_header(s.inner);
        }
        if let Some(ref s) = self.show_weekdays_header {
            w = w.show_weekdays_header(s.inner);
        }
        if let Some(ref b) = self.block {
            w = w.block(b.to_ratatui());
        }
        w
    }
}

impl Monthly {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        let error = RefCell::new(None);
        let styler = match &self.events {
            EventSource::Store(store) => ActiveStyler::Store(store.lock().clone()),
            EventSource::Callback(Some(callback)) => ActiveStyler::Callback {
                callback,
                error: &error,
            },
            EventSource::Callback(None) => ActiveStyler::Store(REventStore::default()),
        };
        frame.render_widget(self.to_ratatui(styler), area);
        match error.into_inner() {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }
}

#[pymethods]
impl Monthly {
    /// Create a monthly calendar for the month containing `display_date`.
    ///
    /// Args:
    ///     display_date: Any date in the month to display.
    ///     events:       A live event store, callable, or object with `get_style(date)`.
    ///                   Callbacks return a `Style` or `None` for each rendered date.
    ///                   Store-backed calendars snapshot events once per render.
    #[new]
    pub fn new(display_date: &CalendarDate, events: &Bound<'_, PyAny>) -> PyResult<Self> {
        let events = if let Ok(store) = events.extract::<CalendarEventStore>() {
            EventSource::Store(store)
        } else if events.is_callable() {
            EventSource::Callback(Some(events.clone().unbind()))
        } else if events.hasattr("get_style")? {
            let callback = events.getattr("get_style")?;
            if !callback.is_callable() {
                return Err(PyTypeError::new_err("get_style must be callable"));
            }
            EventSource::Callback(Some(callback.unbind()))
        } else {
            return Err(PyTypeError::new_err(
                "events must be a CalendarEventStore or a callable taking a CalendarDate",
            ));
        };
        Ok(Self {
            display_date: display_date.clone(),
            events,
            block: None,
            default_style: None,
            show_surrounding: None,
            show_month_header: None,
            show_weekdays_header: None,
        })
    }

    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        if let EventSource::Callback(callback) = &self.events {
            visit.call(callback)?;
        }
        Ok(())
    }

    fn __clear__(&mut self) {
        if let EventSource::Callback(callback) = &mut self.events {
            drop(callback.take());
        }
    }

    /// Wrap the calendar in a `Block`.
    pub fn block(&self, block: &Block) -> Self {
        let mut c = self.clone();
        c.block = Some(block.clone());
        c
    }

    /// Set the default style applied to all un-styled days.
    pub fn default_style(&self, style: &Style) -> Self {
        let mut c = self.clone();
        c.default_style = Some(style.clone());
        c
    }

    /// Show dates from the preceding/following months in `style`.
    /// Pass `Style()` (default) to show them unstyled.
    pub fn show_surrounding(&self, style: &Style) -> Self {
        let mut c = self.clone();
        c.show_surrounding = Some(style.clone());
        c
    }

    /// Show the month/year header line in `style`.
    pub fn show_month_header(&self, style: &Style) -> Self {
        let mut c = self.clone();
        c.show_month_header = Some(style.clone());
        c
    }

    /// Show the weekday abbreviations header (Su Mo Tu …) in `style`.
    pub fn show_weekdays_header(&self, style: &Style) -> Self {
        let mut c = self.clone();
        c.show_weekdays_header = Some(style.clone());
        c
    }

    /// Width in columns needed to render the calendar (accounts for the block).
    pub fn width(&self) -> u16 {
        self.to_ratatui(REventStore::default()).width()
    }

    /// Height in lines needed to render the calendar (accounts for the block).
    pub fn height(&self) -> u16 {
        self.to_ratatui(REventStore::default()).height()
    }

    fn __repr__(&self) -> String {
        format!(
            "Monthly({}-{:02})",
            self.display_date.inner.year(),
            self.display_date.inner.month() as u8
        )
    }
}

// ─── Registration ─────────────────────────────────────────────────────────────

pub fn register_calendar(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<CalendarDate>()?;
    m.add_class::<CalendarEventStore>()?;
    m.add_class::<Monthly>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_dates_roundtrip() {
        let d = CalendarDate::from_ymd(2024, 3, 15).unwrap();
        assert_eq!((d.year(), d.month(), d.day()), (2024, 3, 15));
    }

    #[test]
    fn invalid_dates_err() {
        assert!(CalendarDate::from_ymd(2024, 2, 30).is_err());
        assert!(CalendarDate::from_ymd(2024, 13, 1).is_err());
        assert!(CalendarDate::from_ymd(2024, 0, 10).is_err());
    }

    #[test]
    fn today_matches_time_crate() {
        let today = OffsetDateTime::now_utc().date();
        let d = CalendarDate::today();
        assert_eq!(
            (d.year(), d.month(), d.day()),
            (today.year(), today.month() as u8, today.day())
        );
    }
}
