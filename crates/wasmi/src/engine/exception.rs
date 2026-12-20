//! Support for the subset of the Wasm `exception-handling` proposal that Wasmi implements.
//!
//! # Design
//!
//! - A `try_table` is compiled to a landing pad per `catch` clause and a body.
//!   Landing pads sit in front of the body and normal control flow branches over them.
//! - Each `catch` clause yields an [`ExceptionHandler`] that maps the byte range of the
//!   `try_table` body within the function's encoded operators to its landing pad.
//! - The handlers of a compiled function are registered with the [`Engine`] in an
//!   [`ExceptionHandlerRegistry`] keyed by the address of the function's operators.
//!   Executions only consult the registry while unwinding, so code without exceptions
//!   pays nothing.
//! - Tags are module-local. A tag is identified by the instance that executes the
//!   `throw` together with its module tag index, which keeps instances of the same
//!   module apart.
//!
//! [`Engine`]: crate::Engine

use alloc::{boxed::Box, collections::BTreeMap};
use core::fmt;

/// A single `catch` clause of a compiled `try_table`.
///
/// # Note
///
/// All offsets are byte offsets into the encoded operators of the function.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ExceptionHandler {
    /// The start of the `try_table` body (inclusive).
    pub start: u32,
    /// The end of the `try_table` body (exclusive).
    pub end: u32,
    /// The module-local index of the caught tag.
    pub tag: u32,
    /// The start of the landing pad of the `catch` clause.
    pub pad: u32,
}

impl ExceptionHandler {
    /// Returns `true` if `self` covers the operator at `offset` and catches `tag`.
    fn matches(&self, offset: u32, tag: u32) -> bool {
        self.tag == tag && self.start <= offset && offset < self.end
    }
}

/// The exception handlers of a single compiled function.
#[derive(Debug)]
struct HandlerTable {
    /// The number of bytes of the function's encoded operators.
    len: usize,
    /// The exception handlers ordered from innermost to outermost `try_table`.
    handlers: Box<[ExceptionHandler]>,
}

/// Maps the operator addresses of compiled functions to their exception handlers.
///
/// # Note
///
/// Encoded operators of compiled functions live as long as their [`Engine`] and
/// are never moved, so their address identifies them for the lifetime of the
/// [`Engine`] that owns both them and this registry.
///
/// [`Engine`]: crate::Engine
#[derive(Debug, Default)]
pub struct ExceptionHandlerRegistry {
    /// The handler tables keyed by the start address of the function's operators.
    tables: BTreeMap<usize, HandlerTable>,
}

impl ExceptionHandlerRegistry {
    /// Registers the exception `handlers` of the compiled function with operators `ops`.
    ///
    /// `handlers` must be ordered from innermost to outermost `try_table`.
    pub fn register(&mut self, ops: &[u8], handlers: Box<[ExceptionHandler]>) {
        if handlers.is_empty() {
            return;
        }
        let start = ops.as_ptr() as usize;
        let table = HandlerTable {
            len: ops.len(),
            handlers,
        };
        self.tables.insert(start, table);
    }

    /// Returns the address of the landing pad that catches `tag` at operator address `addr`.
    ///
    /// # Note
    ///
    /// `addr` must point into the operator that threw or performed the call that
    /// is currently being unwound, not to the operator following it.
    ///
    /// Returns `None` if no `try_table` of the function at `addr` catches `tag` at `addr`.
    pub fn find(&self, addr: usize, tag: u32) -> Option<usize> {
        let (&start, table) = self.tables.range(..=addr).next_back()?;
        let offset = addr - start;
        if offset >= table.len {
            return None;
        }
        let offset = u32::try_from(offset).ok()?;
        let handler = table
            .handlers
            .iter()
            .find(|handler| handler.matches(offset, tag))?;
        Some(start + handler.pad as usize)
    }
}

/// A Wasm exception that was thrown and not caught by any Wasm frame of the execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncaughtExceptionError {
    /// The module-local index of the tag of the exception.
    tag: u32,
    /// The payload of the exception as raw 64-bit cells.
    payload: Box<[u64]>,
}

impl UncaughtExceptionError {
    /// Creates a new [`UncaughtExceptionError`].
    pub(crate) fn new(tag: u32, payload: Box<[u64]>) -> Self {
        Self { tag, payload }
    }

    /// Returns the index of the exception's tag within the module that threw it.
    pub fn tag_index(&self) -> u32 {
        self.tag
    }

    /// Returns the payload of the exception as raw 64-bit cells in parameter order.
    ///
    /// # Note
    ///
    /// Each `i32`, `i64`, `f32`, `f64`, `funcref` and `externref` payload value occupies
    /// one cell, a `v128` value occupies two cells.
    pub fn payload(&self) -> &[u64] {
        &self.payload
    }
}

impl core::error::Error for UncaughtExceptionError {}

impl fmt::Display for UncaughtExceptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "uncaught Wasm exception with tag index {} and {} payload cell(s)",
            self.tag,
            self.payload.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn find_prefers_innermost_matching_handler() {
        let ops = vec![0_u8; 64];
        let mut registry = ExceptionHandlerRegistry::default();
        let handlers = [
            // inner `try_table` catching tag 1
            ExceptionHandler {
                start: 16,
                end: 32,
                tag: 1,
                pad: 8,
            },
            // outer `try_table` catching tag 0 and tag 1
            ExceptionHandler {
                start: 8,
                end: 48,
                tag: 0,
                pad: 0,
            },
            ExceptionHandler {
                start: 8,
                end: 48,
                tag: 1,
                pad: 4,
            },
        ];
        registry.register(&ops, handlers.into());
        let base = ops.as_ptr() as usize;
        assert_eq!(registry.find(base + 20, 1), Some(base + 8));
        assert_eq!(registry.find(base + 20, 0), Some(base));
        assert_eq!(registry.find(base + 40, 1), Some(base + 4));
        assert_eq!(registry.find(base + 48, 1), None);
        assert_eq!(registry.find(base + 2, 0), None);
        assert_eq!(registry.find(base + 20, 2), None);
        assert_eq!(registry.find(base + 64, 0), None);
    }
}
