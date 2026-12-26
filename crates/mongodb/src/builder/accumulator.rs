//! `MongoDB\Builder\Accumulator`: the factory of the accumulators and
//! window functions.
//!
//! Upstream: mongodb/mongodb src/Builder/Accumulator.php

use php2rs_compatibility_tools::value::{Thrown, Value};

use super::operator::Argument;
pub use super::operators::accumulator::*;
use super::window::OutputWindow;

/// `outputWindow($operator, $documents, $range, $unit)`: a window operator
/// for the `$setWindowFields` stage, with its window boundaries.
pub fn output_window(
    operator: impl Argument,
    documents: impl Argument,
    range: impl Argument,
    unit: impl Argument,
) -> Result<Value, Thrown> {
    OutputWindow::create(
        "MongoDB\\Builder\\Accumulator::outputWindow",
        [operator.into(), documents.into(), range.into(), unit.into()],
    )
}
