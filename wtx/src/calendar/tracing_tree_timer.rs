use crate::calendar::Datetime;
use core::{fmt::Write, time::Duration};
use tracing_tree::time::FormatTime;

/// Invokes the current time for logging purposes.
#[derive(Debug)]
pub struct TracingTreeTimer {}

impl FormatTime for TracingTreeTimer {
  #[inline]
  fn format_time(&self, w: &mut impl Write) -> core::fmt::Result {
    w.write_str(Datetime::now().unwrap_or_default().trunc_to_milliseconds().iso8601().as_str())
  }

  #[inline]
  fn style_timestamp(&self, _: bool, elapsed: Duration, w: &mut impl Write) -> core::fmt::Result {
    let milliseconds = elapsed.as_millis();
    write!(w, "{milliseconds:>4}ms")
  }
}
