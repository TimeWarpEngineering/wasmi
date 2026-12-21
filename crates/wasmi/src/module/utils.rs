use crate::{
    Error,
    FuncType,
    GlobalType,
    MemoryType,
    Mutability,
    RefType,
    TableType,
    ValType,
    engine::TranslationError,
};
use core::fmt;
use wasmparser::AbstractHeapType;

/// Returns an error if Wasmi cannot represent the Wasm reference type `ref_type`.
///
/// # Note
///
/// This rejects `exnref`, which Wasm validation admits once the
/// `exception-handling` proposal is enabled but which Wasmi does not support.
pub fn check_ref_type(ref_type: wasmparser::RefType) -> Result<(), Error> {
    match ref_type {
        wasmparser::RefType::FUNCREF | wasmparser::RefType::EXTERNREF => Ok(()),
        unsupported => Err(Error::from(TranslationError::unsupported_value_type(
            wasmparser::ValType::Ref(unsupported),
        ))),
    }
}

/// Returns an error if Wasmi cannot represent the Wasm heap type `heap_type` as nullable reference.
pub fn check_heap_type(heap_type: wasmparser::HeapType) -> Result<(), Error> {
    match wasmparser::RefType::new(true, heap_type) {
        Some(ref_type) => check_ref_type(ref_type),
        None => Err(Error::from(TranslationError::UnsupportedExceptionForm(
            "unrepresentable heap type",
        ))),
    }
}

/// Returns an error if Wasmi cannot represent the Wasm value type `value_type`.
pub fn check_val_type(value_type: wasmparser::ValType) -> Result<(), Error> {
    match value_type {
        wasmparser::ValType::Ref(ref_type) => check_ref_type(ref_type),
        _ => Ok(()),
    }
}

/// Returns an error if Wasmi cannot represent any of the types of `func_type`.
pub fn check_func_type(func_type: &wasmparser::FuncType) -> Result<(), Error> {
    for ty in func_type.params().iter().chain(func_type.results()) {
        check_val_type(*ty)?;
    }
    Ok(())
}

/// Returns an error if Wasmi cannot represent the Wasm block type `block_type`.
pub fn check_block_type(block_type: wasmparser::BlockType) -> Result<(), Error> {
    match block_type {
        wasmparser::BlockType::Type(ty) => check_val_type(ty),
        wasmparser::BlockType::Empty | wasmparser::BlockType::FuncType(_) => Ok(()),
    }
}

/// Returns an error if `try_table` lies outside the `exception-handling` subset Wasmi supports.
///
/// # Note
///
/// - Wasmi supports plain tagged `catch` clauses only.
/// - `enabled` tells whether the `exception-handling` proposal is enabled.
pub fn check_try_table(try_table: &wasmparser::TryTable, enabled: bool) -> Result<(), Error> {
    if !enabled {
        return Err(exception_form_error(false, "try_table"));
    }
    check_block_type(try_table.ty)?;
    for catch in &try_table.catches {
        let form = match catch {
            wasmparser::Catch::One { .. } => continue,
            wasmparser::Catch::OneRef { .. } => "catch_ref clause",
            wasmparser::Catch::All { .. } => "catch_all clause",
            wasmparser::Catch::AllRef { .. } => "catch_all_ref clause",
        };
        return Err(exception_form_error(true, form));
    }
    Ok(())
}

/// Returns an error if `payload` uses Wasm types or exception forms outside Wasmi's subset.
///
/// # Note
///
/// - This mirrors the checks that [`Module::new`] applies while it parses and translates.
/// - `exceptions` tells whether the `exception-handling` proposal is enabled.
///
/// [`Module::new`]: crate::Module::new
#[cfg(feature = "validate")]
pub fn check_payload(payload: &wasmparser::Payload, exceptions: bool) -> Result<(), Error> {
    use wasmparser::{ExternalKind, Payload, TypeRef};
    match payload {
        Payload::TypeSection(section) => {
            for rec_group in section.clone() {
                for sub_type in rec_group?.into_types() {
                    if let wasmparser::CompositeInnerType::Func(func_type) =
                        &sub_type.composite_type.inner
                    {
                        check_func_type(func_type)?;
                    }
                }
            }
        }
        Payload::ImportSection(section) => {
            for import in section.clone() {
                match import?.ty {
                    TypeRef::Tag(_) => return Err(exception_form_error(exceptions, "tag import")),
                    TypeRef::Global(ty) => check_val_type(ty.content_type)?,
                    TypeRef::Table(ty) => check_ref_type(ty.element_type)?,
                    TypeRef::Func(_) | TypeRef::Memory(_) => {}
                }
            }
        }
        Payload::TableSection(section) => {
            for table in section.clone() {
                check_ref_type(table?.ty.element_type)?;
            }
        }
        Payload::GlobalSection(section) => {
            for global in section.clone() {
                check_val_type(global?.ty.content_type)?;
            }
        }
        Payload::ElementSection(section) => {
            for element in section.clone() {
                if let wasmparser::ElementItems::Expressions(ref_type, _) = element?.items {
                    check_ref_type(ref_type)?;
                }
            }
        }
        Payload::ExportSection(section) => {
            for export in section.clone() {
                if let ExternalKind::Tag = export?.kind {
                    return Err(exception_form_error(exceptions, "tag export"));
                }
            }
        }
        Payload::CodeSectionEntry(body) => check_func_body(body, exceptions)?,
        _ => {}
    }
    Ok(())
}

/// Returns an error if the function `body` uses Wasm types or exception forms outside Wasmi's subset.
#[cfg(feature = "validate")]
fn check_func_body(body: &wasmparser::FunctionBody, exceptions: bool) -> Result<(), Error> {
    use wasmparser::Operator;
    for local in body.get_locals_reader()? {
        let (_, ty) = local?;
        check_val_type(ty)?;
    }
    let mut reader = body.get_operators_reader()?;
    while !reader.eof() {
        match reader.read()? {
            Operator::Block { blockty } | Operator::Loop { blockty } | Operator::If { blockty } => {
                check_block_type(blockty)?
            }
            Operator::TryTable { try_table } => check_try_table(&try_table, exceptions)?,
            Operator::Throw { .. } if !exceptions => {
                return Err(exception_form_error(false, "throw"));
            }
            Operator::ThrowRef => return Err(exception_form_error(exceptions, "throw_ref")),
            Operator::Try { .. }
            | Operator::Catch { .. }
            | Operator::CatchAll
            | Operator::Rethrow { .. }
            | Operator::Delegate { .. } => {
                return Err(exception_form_error(
                    exceptions,
                    "legacy exception instruction",
                ));
            }
            Operator::TypedSelect { ty } => check_val_type(ty)?,
            Operator::RefNull { hty } => check_heap_type(hty)?,
            _ => {}
        }
    }
    Ok(())
}

/// Returns the error for a Wasm `exception-handling` construct.
///
/// - If `enabled` is `false` the proposal is disabled.
/// - Otherwise `form` lies outside the subset that Wasmi supports.
pub fn exception_form_error(enabled: bool, form: &'static str) -> Error {
    match enabled {
        true => Error::from(TranslationError::UnsupportedExceptionForm(form)),
        false => Error::from(TranslationError::ExceptionsDisabled),
    }
}

/// Debug-formats the wrapped value if the `debug` crate feature is enabled.
///
/// Prints the type name of the wrapped value otherwise.
///
/// # Note
///
/// This is intended for panic messages that debug-print types which Wasmi
/// does not control, such as `wasmparser` definitions, where their `Debug`
/// implementations cannot be replaced by trivial ones when the `debug`
/// crate feature is disabled.
pub struct MaybeDebug<'a, T>(pub &'a T);

impl<T: fmt::Debug> fmt::Debug for MaybeDebug<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        #[cfg(feature = "debug")]
        {
            fmt::Debug::fmt(self.0, f)
        }
        #[cfg(not(feature = "debug"))]
        {
            let _ = &self.0;
            f.write_str(core::any::type_name::<T>())
        }
    }
}

/// Types that can be created from `wasmparser` definitions.
pub(crate) trait FromWasmparser<T> {
    /// Create `Self` from the `wasmparser` definition.
    ///
    /// # Panics
    ///
    /// If creation of `Self` is not possible.
    fn from_wasmparser(value: T) -> Self;
}

impl FromWasmparser<wasmparser::TableType> for TableType {
    /// Creates a new [`TableType`] from the given `wasmparser` primitive.
    ///
    /// # Dev. Note
    ///
    /// We do not use the `From` trait here so that this conversion
    /// routine does not become part of the public API of [`TableType`].
    fn from_wasmparser(table_type: wasmparser::TableType) -> Self {
        let element = WasmiRefType::from(table_type.element_type).into_inner();
        let minimum: u64 = table_type.initial;
        let maximum: Option<u64> = table_type.maximum;
        match table_type.table64 {
            true => Self::new64(element, minimum, maximum),
            false => {
                let Ok(minimum) = u32::try_from(minimum) else {
                    panic!("invalid 32-bit table.minimum: {minimum}")
                };
                let Ok(maximum) = maximum.map(u32::try_from).transpose() else {
                    panic!("invalid 32-bit table.maximum: {maximum:?}")
                };
                Self::new(element, minimum, maximum)
            }
        }
    }
}

impl FromWasmparser<wasmparser::MemoryType> for MemoryType {
    /// Creates a new [`MemoryType`] from the given `wasmparser` primitive.
    ///
    /// # Dev. Note
    ///
    /// We do not use the `From` trait here so that this conversion
    /// routine does not become part of the public API of [`MemoryType`].
    fn from_wasmparser(memory_type: wasmparser::MemoryType) -> Self {
        assert!(
            !memory_type.shared,
            "wasmi does not support the `threads` Wasm proposal"
        );
        let mut b = Self::builder();
        b.min(memory_type.initial);
        b.max(memory_type.maximum);
        b.memory64(memory_type.memory64);
        if let Some(page_size_log2) = memory_type.page_size_log2 {
            let Ok(page_size_log2) = u8::try_from(page_size_log2) else {
                panic!("page size (in log2) must be a valid `u8` if any");
            };
            b.page_size_log2(page_size_log2);
        }
        b.build()
            .unwrap_or_else(|err| panic!("received invalid `MemoryType` from `wasmparser`: {err}"))
    }
}

impl FromWasmparser<wasmparser::GlobalType> for GlobalType {
    /// Creates a new [`GlobalType`] from the given `wasmparser` primitive.
    ///
    /// # Dev. Note
    ///
    /// We do not use the `From` trait here so that this conversion
    /// routine does not become part of the public API of [`GlobalType`].
    fn from_wasmparser(global_type: wasmparser::GlobalType) -> Self {
        let value_type = WasmiValueType::from(global_type.content_type).into_inner();
        let mutability = match global_type.mutable {
            true => Mutability::Var,
            false => Mutability::Const,
        };
        Self::new(value_type, mutability)
    }
}

impl FromWasmparser<&wasmparser::FuncType> for FuncType {
    /// Creates a new [`FuncType`] from the given `wasmparser` primitive.
    ///
    /// # Dev. Note
    ///
    /// We do not use the `From` trait here so that this conversion
    /// routine does not become part of the public API of [`FuncType`].
    fn from_wasmparser(func_type: &wasmparser::FuncType) -> Self {
        /// Returns the [`ValType`] from the given [`wasmparser::Type`].
        ///
        /// # Panics
        ///
        /// If the [`wasmparser::Type`] is not supported by Wasmi.
        fn extract_value_type(value_type: &wasmparser::ValType) -> ValType {
            WasmiValueType::from(*value_type).into_inner()
        }
        let params = func_type.params().iter().map(extract_value_type);
        let results = func_type.results().iter().map(extract_value_type);
        Self::new(params, results)
    }
}

/// A Wasmi [`RefType`].
///
/// # Note
///
/// This new-type wrapper exists so that we can implement the `From` trait.
pub struct WasmiRefType {
    inner: RefType,
}

impl WasmiRefType {
    /// Returns the inner [`RefType`].
    pub fn into_inner(self) -> RefType {
        self.inner
    }
}

impl From<RefType> for WasmiRefType {
    fn from(inner: RefType) -> Self {
        Self { inner }
    }
}

impl From<wasmparser::HeapType> for WasmiRefType {
    fn from(heap_type: wasmparser::HeapType) -> Self {
        match heap_type {
            wasmparser::HeapType::Abstract {
                shared: false,
                ty: AbstractHeapType::Func,
            } => Self::from(RefType::Func),
            wasmparser::HeapType::Abstract {
                shared: false,
                ty: AbstractHeapType::Extern,
            } => Self::from(RefType::Extern),
            unsupported => {
                panic!(
                    "encountered unsupported heap type: {:?}",
                    MaybeDebug(&unsupported)
                )
            }
        }
    }
}

impl From<wasmparser::RefType> for WasmiRefType {
    fn from(ref_type: wasmparser::RefType) -> Self {
        match ref_type {
            wasmparser::RefType::FUNCREF => Self::from(RefType::Func),
            wasmparser::RefType::EXTERNREF => Self::from(RefType::Extern),
            unsupported => {
                panic!(
                    "encountered unsupported reference type: {:?}",
                    MaybeDebug(&unsupported)
                )
            }
        }
    }
}

/// A Wasmi [`ValType`].
///
/// # Note
///
/// This new-type wrapper exists so that we can implement the `From` trait.
pub struct WasmiValueType {
    inner: ValType,
}

impl WasmiValueType {
    /// Returns the inner [`ValType`].
    pub fn into_inner(self) -> ValType {
        self.inner
    }
}

impl From<ValType> for WasmiValueType {
    fn from(value: ValType) -> Self {
        Self { inner: value }
    }
}

impl From<wasmparser::HeapType> for WasmiValueType {
    fn from(heap_type: wasmparser::HeapType) -> Self {
        Self::from(ValType::from(WasmiRefType::from(heap_type).into_inner()))
    }
}

impl From<wasmparser::RefType> for WasmiValueType {
    fn from(ref_type: wasmparser::RefType) -> Self {
        Self::from(ValType::from(WasmiRefType::from(ref_type).into_inner()))
    }
}

impl From<wasmparser::ValType> for WasmiValueType {
    fn from(value_type: wasmparser::ValType) -> Self {
        match value_type {
            wasmparser::ValType::I32 => Self::from(ValType::I32),
            wasmparser::ValType::I64 => Self::from(ValType::I64),
            wasmparser::ValType::F32 => Self::from(ValType::F32),
            wasmparser::ValType::F64 => Self::from(ValType::F64),
            wasmparser::ValType::V128 => Self::from(ValType::V128),
            wasmparser::ValType::Ref(ref_type) => Self::from(ref_type),
        }
    }
}
