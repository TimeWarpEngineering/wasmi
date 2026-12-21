//! Tests for the supported subset of the Wasm `exception-handling` proposal.
//!
//! The supported subset is module-defined tags, `throw` and `try_table` with plain `catch`
//! clauses. Everything else of the proposal must be rejected with an error.

use wasmi::{
    Caller,
    CompilationMode,
    Config,
    Engine,
    Error,
    ExternRef,
    Func,
    Instance,
    Linker,
    Module,
    Nullable,
    Store,
    TrapCode,
    TypedFunc,
    TypedResumableCall,
    Val,
    WasmParams,
    WasmResults,
    errors::ErrorKind,
};

/// All compilation modes, each of which must behave the same.
const MODES: [CompilationMode; 3] = [
    CompilationMode::Eager,
    CompilationMode::LazyTranslation,
    CompilationMode::Lazy,
];

/// Returns a [`Config`] that enables exceptions with compilation `mode`.
fn config(mode: CompilationMode) -> Config {
    let mut config = Config::default();
    config.wasm_exceptions(true);
    config.wasm_tail_call(true);
    config.compilation_mode(mode);
    config
}

/// Compiles `wat` with `config`.
fn compile(config: &Config, wat: &str) -> Result<Module, Error> {
    let wasm = wat::parse_str(wat).unwrap();
    let engine = Engine::new(config);
    Module::new(&engine, &wasm[..])
}

/// Instantiates `wat` with `config` and no imports.
fn instantiate(config: &Config, wat: &str) -> (Store<()>, Instance) {
    let module = compile(config, wat).unwrap();
    let mut store = Store::new(module.engine(), ());
    let linker = <Linker<()>>::new(module.engine());
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    (store, instance)
}

/// Returns the typed exported function `name` of `instance`.
fn typed<Params, Results>(
    store: &Store<()>,
    instance: &Instance,
    name: &str,
) -> TypedFunc<Params, Results>
where
    Params: WasmParams,
    Results: WasmResults,
{
    instance
        .get_typed_func::<Params, Results>(store, name)
        .unwrap()
}

/// Asserts that `error` is an uncaught exception with `tag_index` and `payload`.
#[track_caller]
fn assert_uncaught(error: &Error, tag_index: u32, payload: &[u64]) {
    let Some(uncaught) = error.kind().as_uncaught_exception() else {
        panic!("expected an uncaught exception but found: {error}")
    };
    assert_eq!(uncaught.tag_index(), tag_index);
    assert_eq!(uncaught.payload(), payload);
}

/// Where the invalid construct of a rejection case sits.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Level {
    /// A module level construct such as a type, tag, import, export, global or table.
    ///
    /// `Module::new` must reject it in every compilation mode.
    Module,
    /// A construct in the body of the exported function `f`.
    ///
    /// [`CompilationMode::Lazy`] may defer it to the first call of `f`.
    Body,
}

/// Asserts that `Module::validate` and `Module::new` reject `wat` and returns the error.
///
/// [`CompilationMode::Lazy`] defers validation of function bodies to their first call,
/// so with it `Module::new` may accept a [`Level::Body`] case. That case must export `f`,
/// and the first call of `f` must fail. Its error is returned.
#[track_caller]
fn assert_rejected(config: &Config, mode: CompilationMode, level: Level, wat: &str) -> Error {
    let wasm = wat::parse_str(wat).unwrap();
    let engine = Engine::new(config);
    let validate_error = Module::validate(&engine, &wasm[..]).unwrap_err();
    let module = match Module::new(&engine, &wasm[..]) {
        Err(error) => return error,
        Ok(module) => module,
    };
    assert!(
        level == Level::Body && matches!(mode, CompilationMode::Lazy),
        "{wat}: `Module::new` in {mode:?} mode accepted what `Module::validate` rejected: {validate_error}"
    );
    let mut store = Store::new(&engine, ());
    let instance = <Linker<()>>::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let func = instance
        .get_func(&store, "f")
        .unwrap_or_else(|| panic!("{wat}: a body level case must export `f`"));
    let ty = func.ty(&store);
    let params: Vec<Val> = ty
        .params()
        .iter()
        .copied()
        .map(Val::default_for_ty)
        .collect();
    let mut results: Vec<Val> = ty
        .results()
        .iter()
        .copied()
        .map(Val::default_for_ty)
        .collect();
    match func.call(&mut store, &params, &mut results) {
        Ok(()) => panic!("{wat}: the first call compiled an invalid function body"),
        Err(error) => error,
    }
}

const PAYLOADS: &str = r#"
    (module
        (tag $e (param i32 i64 f32 f64))
        (func $thrower (param i32 i64 f32 f64)
            (local.get 0) (local.get 1) (local.get 2) (local.get 3)
            (throw $e)
        )
        ;; Throws in a callee and catches in the caller.
        (func (export "through_call") (param i32 i64 f32 f64) (result i32 i64 f32 f64)
            (block $h (result i32 i64 f32 f64)
                (try_table (catch $e $h)
                    (local.get 0) (local.get 1) (local.get 2) (local.get 3)
                    (call $thrower)
                )
                (unreachable)
            )
        )
        ;; Throws and catches within the same frame using computed payloads.
        (func (export "same_frame") (param i32 i64 f32 f64) (result i32 i64 f32 f64)
            (block $h (result i32 i64 f32 f64)
                (try_table (result i32) (catch $e $h)
                    (i32.add (local.get 0) (i32.const 1))
                    (i64.mul (local.get 1) (i64.const 2))
                    (f32.neg (local.get 2))
                    (f64.add (local.get 3) (f64.const 0.5))
                    (throw $e)
                )
                (unreachable)
            )
        )
    )
"#;

#[test]
fn typed_payloads_keep_values_and_order() {
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), PAYLOADS);
        let through_call =
            typed::<(i32, i64, f32, f64), (i32, i64, f32, f64)>(&store, &instance, "through_call");
        let same_frame =
            typed::<(i32, i64, f32, f64), (i32, i64, f32, f64)>(&store, &instance, "same_frame");
        let inputs = (-7, i64::MIN + 3, 1.25_f32, -2.5_f64);
        assert_eq!(through_call.call(&mut store, inputs).unwrap(), inputs);
        assert_eq!(
            same_frame.call(&mut store, inputs).unwrap(),
            (-6, (i64::MIN + 3).wrapping_mul(2), -1.25, -2.0)
        );
    }
}

#[test]
fn reference_payloads_keep_identity() {
    let wat = r#"
        (module
            (tag $e (param externref funcref))
            (func $f (export "f"))
            (elem declare func $f)
            (func (export "roundtrip") (param externref) (result externref funcref)
                (block $h (result externref funcref)
                    (try_table (catch $e $h)
                        (local.get 0)
                        (ref.func $f)
                        (throw $e)
                    )
                    (unreachable)
                )
            )
        )
    "#;
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), wat);
        let roundtrip = typed::<Nullable<ExternRef>, (Nullable<ExternRef>, Nullable<Func>)>(
            &store,
            &instance,
            "roundtrip",
        );
        let value = ExternRef::new(&mut store, 42_i32);
        let (externref, funcref) = roundtrip.call(&mut store, Nullable::Val(value)).unwrap();
        let externref = externref.val().copied().unwrap();
        assert_eq!(
            externref.data(&store).downcast_ref::<i32>().copied(),
            Some(42)
        );
        let expected = instance.get_func(&store, "f").unwrap();
        let funcref = funcref.val().copied().unwrap();
        assert_eq!(funcref.ty(&store), expected.ty(&store));
    }
}

#[test]
fn tags_are_distinct_within_a_module() {
    let wat = r#"
        (module
            (tag $a (param i32))
            (tag $b (param i32))
            ;; Returns `100 + x` if the outer handler catches tag `$b`.
            (func (export "skip_inner") (param i32) (result i32)
                (block $outer (result i32)
                    (block $inner (result i32)
                        (try_table (catch $b $outer)
                            (try_table (catch $a $inner)
                                (local.get 0)
                                (throw $b)
                            )
                        )
                        (unreachable)
                    )
                    (i32.const 1000)
                    (i32.add)
                    (return)
                )
                (i32.const 100)
                (i32.add)
            )
        )
    "#;
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), wat);
        let skip_inner = typed::<i32, i32>(&store, &instance, "skip_inner");
        assert_eq!(skip_inner.call(&mut store, 5).unwrap(), 105);
    }
}

const NESTED: &str = r#"
    (module
        (tag $a (param i32))
        (tag $b (param i32))
        (func $throw (param i32 i32)
            (if (i32.eqz (local.get 0))
                (then (throw $a (local.get 1)))
                (else (throw $b (local.get 1)))
            )
        )
        ;; `which = 0` throws `$a` and `which != 0` throws `$b`.
        ;;
        ;; - The inner handler catches `$a` and returns `10 + x`.
        ;; - The outer handler catches `$a` and `$b` and returns `20 + x` or `30 + x`.
        (func (export "nested") (param $which i32) (param $x i32) (result i32)
            (block $outer_b (result i32)
                (block $outer_a (result i32)
                    (try_table (catch $a $outer_a) (catch $b $outer_b)
                        (block $inner_a (result i32)
                            (try_table (catch $a $inner_a)
                                (call $throw (local.get $which) (local.get $x))
                            )
                            (unreachable)
                        )
                        (i32.const 10)
                        (i32.add)
                        (return)
                    )
                    (unreachable)
                )
                (i32.const 20)
                (i32.add)
                (return)
            )
            (i32.const 30)
            (i32.add)
        )
        ;; The first matching `catch` clause in clause order wins.
        (func (export "first_clause") (result i32)
            (block $second (result i32)
                (block $first (result i32)
                    (try_table (catch $a $first) (catch $a $second)
                        (call $throw (i32.const 0) (i32.const 1))
                    )
                    (unreachable)
                )
                (return)
            )
            (i32.const 100)
            (i32.add)
        )
        ;; A handler that already caught does not catch a later exception
        ;; thrown after its `try_table` ended.
        (func (export "after_try") (result i32)
            (block $h (result i32)
                (try_table (catch $a $h)
                    (nop)
                )
                (call $throw (i32.const 0) (i32.const 7))
                (unreachable)
            )
        )
    )
"#;

#[test]
fn nested_handlers_select_innermost_match() {
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), NESTED);
        let nested = typed::<(i32, i32), i32>(&store, &instance, "nested");
        let first_clause = typed::<(), i32>(&store, &instance, "first_clause");
        let after_try = typed::<(), i32>(&store, &instance, "after_try");
        assert_eq!(nested.call(&mut store, (0, 1)).unwrap(), 11);
        assert_eq!(nested.call(&mut store, (1, 1)).unwrap(), 31);
        assert_eq!(first_clause.call(&mut store, ()).unwrap(), 1);
        let error = after_try.call(&mut store, ()).unwrap_err();
        assert_uncaught(&error, 0, &[7]);
        // The store stays usable after an uncaught exception.
        assert_eq!(nested.call(&mut store, (0, 2)).unwrap(), 12);
    }
}

const UNWIND: &str = r#"
    (module
        (tag $e (param i32))
        (tag $empty)
        ;; Recurses `n` times before it throws `$e` with `n_initial`.
        (func $recurse (param $n i32) (param $v i32)
            (if (i32.eqz (local.get $n))
                (then (throw $e (local.get $v)))
            )
            (call $recurse (i32.sub (local.get $n) (i32.const 1)) (local.get $v))
        )
        (func (export "deep") (param $n i32) (result i32)
            (block $h (result i32)
                (try_table (catch $e $h)
                    (call $recurse (local.get $n) (local.get $n))
                )
                (unreachable)
            )
        )
        ;; Operands below the catch target and locals written before the throw survive.
        (func (export "frame_state") (param $x i32) (result i32)
            (local $y i32)
            (i32.mul (local.get $x) (i32.const 7))
            (block $h (result i32)
                (try_table (catch $e $h)
                    (local.set $y (i32.const 11))
                    (call $recurse (i32.const 3) (local.get $x))
                )
                (i32.const 0)
            )
            (i32.add)
            (local.get $y)
            (i32.add)
        )
        ;; Catches to the function body label which returns the payload.
        (func (export "catch_to_return") (result i32)
            (try_table (catch $e 0)
                (call $recurse (i32.const 2) (i32.const 42))
            )
            (i32.const -1)
        )
        ;; Catches to a `loop` label which restarts the loop.
        (func (export "catch_to_loop") (result i32)
            (local $n i32)
            (loop $l
                (try_table (catch $empty $l)
                    (local.set $n (i32.add (local.get $n) (i32.const 1)))
                    (if (i32.lt_u (local.get $n) (i32.const 5))
                        (then (throw $empty))
                    )
                )
            )
            (local.get $n)
        )
        ;; A tail call replaces the frame of `$tail` but the caller still catches.
        (func $tail (param i32)
            (return_call $recurse (i32.const 1) (local.get 0))
        )
        (func (export "through_tail_call") (param i32) (result i32)
            (block $h (result i32)
                (try_table (catch $e $h)
                    (call $tail (local.get 0))
                )
                (unreachable)
            )
        )
        (func $throw_i32 (param i32) (result i32)
            (throw $e (local.get 0))
        )
        ;; A tail call out of the `try_table` frame leaves its handler behind.
        (func (export "tail_call_leaves_handler") (param i32) (result i32)
            (block $h (result i32)
                (try_table (catch $e $h)
                    (return_call $throw_i32 (local.get 0))
                )
                (unreachable)
            )
        )
    )
"#;

#[test]
fn unwinding_across_calls() {
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), UNWIND);
        let deep = typed::<i32, i32>(&store, &instance, "deep");
        let frame_state = typed::<i32, i32>(&store, &instance, "frame_state");
        let catch_to_return = typed::<(), i32>(&store, &instance, "catch_to_return");
        let catch_to_loop = typed::<(), i32>(&store, &instance, "catch_to_loop");
        let through_tail_call = typed::<i32, i32>(&store, &instance, "through_tail_call");
        let tail_call_leaves_handler =
            typed::<i32, i32>(&store, &instance, "tail_call_leaves_handler");
        for n in [0, 1, 2, 100, 900] {
            assert_eq!(deep.call(&mut store, n).unwrap(), n);
        }
        // x * 7 + x + 11
        assert_eq!(frame_state.call(&mut store, 3).unwrap(), 35);
        assert_eq!(catch_to_return.call(&mut store, ()).unwrap(), 42);
        assert_eq!(catch_to_loop.call(&mut store, ()).unwrap(), 5);
        assert_eq!(through_tail_call.call(&mut store, 9).unwrap(), 9);
        let error = tail_call_leaves_handler.call(&mut store, 4).unwrap_err();
        assert_uncaught(&error, 0, &[4]);
    }
}

#[test]
fn tags_are_distinct_across_instances() {
    let thrower = r#"
        (module
            (tag $e (param i32))
            (func (export "throw") (param i32)
                (throw $e (local.get 0))
            )
        )
    "#;
    let catcher = r#"
        (module
            (import "thrower" "throw" (func $foreign_throw (param i32)))
            (tag $e (param i32))
            (func $local_throw (param i32)
                (throw $e (local.get 0))
            )
            ;; Returns `-1` if the exception escapes the `try_table`.
            (func (export "catch_foreign") (param i32) (result i32)
                (block $h (result i32)
                    (try_table (catch $e $h)
                        (call $foreign_throw (local.get 0))
                    )
                    (i32.const -1)
                )
            )
            (func (export "catch_local") (param i32) (result i32)
                (block $h (result i32)
                    (try_table (catch $e $h)
                        (call $local_throw (local.get 0))
                    )
                    (i32.const -1)
                )
            )
        )
    "#;
    for mode in MODES {
        let config = config(mode);
        let engine = Engine::new(&config);
        let mut store = <Store<()>>::new(&engine, ());
        let thrower = Module::new(&engine, wat::parse_str(thrower).unwrap()).unwrap();
        let catcher = Module::new(&engine, wat::parse_str(catcher).unwrap()).unwrap();
        let mut linker = <Linker<()>>::new(&engine);
        let thrower = linker.instantiate_and_start(&mut store, &thrower).unwrap();
        linker.instance(&mut store, "thrower", thrower).unwrap();
        let catcher = linker.instantiate_and_start(&mut store, &catcher).unwrap();
        let catch_foreign = typed::<i32, i32>(&store, &catcher, "catch_foreign");
        let catch_local = typed::<i32, i32>(&store, &catcher, "catch_local");
        assert_eq!(catch_local.call(&mut store, 5).unwrap(), 5);
        let error = catch_foreign.call(&mut store, 5).unwrap_err();
        assert_uncaught(&error, 0, &[5]);
    }
}

#[test]
fn tags_are_distinct_across_instances_of_one_module() {
    // Both instances come from the same compiled module, so their tags have the same
    // index and type. A throw from one instance must still escape a handler of the other.
    let wat = r#"
        (module
            (import "peer" "throw" (func $peer_throw (param i32)))
            (tag $e (param i32))
            (func (export "throw") (param i32)
                (throw $e (local.get 0))
            )
            ;; Returns `-1` if the exception escapes the `try_table`.
            (func (export "catch_peer") (param i32) (result i32)
                (block $h (result i32)
                    (try_table (catch $e $h)
                        (call $peer_throw (local.get 0))
                    )
                    (i32.const -1)
                )
            )
            (func (export "catch_own") (param i32) (result i32)
                (block $h (result i32)
                    (try_table (catch $e $h)
                        (call 1 (local.get 0))
                    )
                    (i32.const -1)
                )
            )
        )
    "#;
    for mode in MODES {
        let module = compile(&config(mode), wat).unwrap();
        let engine = module.engine();
        let mut store = <Store<()>>::new(engine, ());
        // The first instance imports a host function that returns normally.
        let mut first_linker = <Linker<()>>::new(engine);
        first_linker
            .func_wrap("peer", "throw", |_caller: Caller<'_, ()>, _value: i32| {})
            .unwrap();
        let first = first_linker
            .instantiate_and_start(&mut store, &module)
            .unwrap();
        // The second instance imports the `throw` export of the first instance.
        let mut second_linker = <Linker<()>>::new(engine);
        second_linker.instance(&mut store, "peer", first).unwrap();
        let second = second_linker
            .instantiate_and_start(&mut store, &module)
            .unwrap();
        // Each instance catches its own tag.
        for instance in [first, second] {
            let catch_own = typed::<i32, i32>(&store, &instance, "catch_own");
            assert_eq!(catch_own.call(&mut store, 6).unwrap(), 6);
        }
        // The first instance's peer returns, so nothing is thrown.
        let first_catch_peer = typed::<i32, i32>(&store, &first, "catch_peer");
        assert_eq!(first_catch_peer.call(&mut store, 7).unwrap(), -1);
        // The second instance does not catch the tag of the first instance.
        let second_catch_peer = typed::<i32, i32>(&store, &second, "catch_peer");
        let error = second_catch_peer.call(&mut store, 8).unwrap_err();
        assert_uncaught(&error, 0, &[8]);
    }
}

#[test]
fn locals_below_constant_block_params_survive_a_catch() {
    // Regression: entering a `block` or `try_table` with a constant parameter on top of
    // a `local.get` must still preserve that local. Otherwise the `local.set` on the
    // normal path spills the local after the throw, and the catch path reads a stale
    // temporary instead of the original value.
    let wat = r#"
        (module
            (tag $e)
            (func $maybe_throw (param i32)
                (if (local.get 0) (then (throw $e)))
            )
            (func (export "f") (param i32 i32) (result i32)
                (local.get 0)
                (i32.const 1)
                (block $h (param i32)
                    (try_table (param i32) (catch $e $h)
                        (drop)
                        (call $maybe_throw (local.get 1))
                        (local.set 0 (i32.const 99))
                    )
                )
            )
            (func (export "nested_const") (param i32 i32) (result i32)
                (local.get 0)
                (i32.const 1)
                (i32.const 2)
                (block $h (param i32 i32)
                    (try_table (param i32 i32) (catch $e $h)
                        (drop)
                        (drop)
                        (call $maybe_throw (local.get 1))
                        (local.set 0 (i32.const 99))
                    )
                )
            )
        )
    "#;
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), wat);
        for name in ["f", "nested_const"] {
            let f = typed::<(i32, i32), i32>(&store, &instance, name);
            // Caught: the local was never written, so the original argument is returned.
            assert_eq!(f.call(&mut store, (42, 1)).unwrap(), 42, "{name}");
            // Not thrown: `local.get 0` was evaluated before `local.set 0`.
            assert_eq!(f.call(&mut store, (42, 0)).unwrap(), 42, "{name}");
        }
    }
}

#[test]
fn traps_and_host_errors_bypass_catches() {
    let wat = r#"
        (module
            (import "host" "fail" (func $host_fail))
            (tag $e)
            (func $div (param i32) (result i32)
                (i32.div_s (i32.const 1) (local.get 0))
            )
            (func (export "trap_unreachable") (result i32)
                (block $h
                    (try_table (catch $e $h)
                        (unreachable)
                    )
                )
                (i32.const -1)
            )
            (func (export "trap_in_callee") (result i32)
                (block $h
                    (try_table (catch $e $h)
                        (drop (call $div (i32.const 0)))
                    )
                )
                (i32.const -1)
            )
            (func (export "host_error") (result i32)
                (block $h
                    (try_table (catch $e $h)
                        (call $host_fail)
                    )
                )
                (i32.const -1)
            )
        )
    "#;
    for mode in MODES {
        let module = compile(&config(mode), wat).unwrap();
        let mut store = Store::new(module.engine(), ());
        let mut linker = <Linker<()>>::new(module.engine());
        linker
            .func_wrap(
                "host",
                "fail",
                |_caller: Caller<'_, ()>| -> Result<(), Error> { Err(Error::new("host failure")) },
            )
            .unwrap();
        let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
        let trap_unreachable = typed::<(), i32>(&store, &instance, "trap_unreachable");
        let trap_in_callee = typed::<(), i32>(&store, &instance, "trap_in_callee");
        let host_error = typed::<(), i32>(&store, &instance, "host_error");
        assert_eq!(
            trap_unreachable
                .call(&mut store, ())
                .unwrap_err()
                .as_trap_code(),
            Some(TrapCode::UnreachableCodeReached)
        );
        assert_eq!(
            trap_in_callee
                .call(&mut store, ())
                .unwrap_err()
                .as_trap_code(),
            Some(TrapCode::IntegerDivisionByZero)
        );
        let error = host_error.call(&mut store, ()).unwrap_err();
        assert!(matches!(error.kind(), ErrorKind::Message(_)), "{error}");
    }
}

#[test]
fn exceptions_do_not_cross_host_functions() {
    let wat = r#"
        (module
            (import "host" "reenter" (func $reenter (param i32)))
            (tag $e (param i32))
            (func (export "throw") (param i32)
                (throw $e (local.get 0))
            )
            (func (export "outer") (param i32) (result i32)
                (block $h (result i32)
                    (try_table (catch $e $h)
                        (call $reenter (local.get 0))
                    )
                    (i32.const -1)
                )
            )
        )
    "#;
    for mode in MODES {
        let module = compile(&config(mode), wat).unwrap();
        let mut store = Store::new(module.engine(), ());
        let mut linker = <Linker<()>>::new(module.engine());
        linker
            .func_wrap(
                "host",
                "reenter",
                |mut caller: Caller<'_, ()>, value: i32| -> Result<(), Error> {
                    let throw = caller
                        .get_export("throw")
                        .and_then(|export| export.into_func())
                        .unwrap()
                        .typed::<i32, ()>(&caller)
                        .unwrap();
                    let error = throw.call(&mut caller, value).unwrap_err();
                    assert_uncaught(&error, 0, &[value as u32 as u64]);
                    Err(error)
                },
            )
            .unwrap();
        let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
        let outer = typed::<i32, i32>(&store, &instance, "outer");
        let error = outer.call(&mut store, 3).unwrap_err();
        assert_uncaught(&error, 0, &[3]);
    }
}

#[test]
fn fuel_is_charged_and_out_of_fuel_still_traps() {
    let wat = r#"
        (module
            (tag $e (param i32))
            (func $throw (param i32)
                (throw $e (local.get 0))
            )
            ;; Throws and catches `n` times.
            (func (export "spin") (param $n i32) (result i32)
                (local $i i32)
                (loop $l
                    (block $h (result i32)
                        (try_table (catch $e $h)
                            (call $throw (local.get $i))
                        )
                        (unreachable)
                    )
                    (local.set $i (i32.add (i32.const 1)))
                    (br_if $l (i32.lt_u (local.get $i) (local.get $n)))
                )
                (local.get $i)
            )
        )
    "#;
    for mode in MODES {
        let mut config = config(mode);
        config.consume_fuel(true);
        let (mut store, instance) = instantiate(&config, wat);
        let spin = typed::<i32, i32>(&store, &instance, "spin");
        // Warm up lazy compilation so that only execution consumes fuel below.
        store.set_fuel(1_000_000).unwrap();
        assert_eq!(spin.call(&mut store, 1).unwrap(), 1);
        store.set_fuel(1_000_000).unwrap();
        assert_eq!(spin.call(&mut store, 10).unwrap(), 10);
        let consumed_10 = 1_000_000 - store.get_fuel().unwrap();
        store.set_fuel(1_000_000).unwrap();
        assert_eq!(spin.call(&mut store, 20).unwrap(), 20);
        let consumed_20 = 1_000_000 - store.get_fuel().unwrap();
        // Each iteration throws, unwinds and catches and must cost a fixed amount of fuel.
        let per_iteration = consumed_20 - consumed_10;
        assert!(per_iteration >= 10, "per iteration: {per_iteration}");
        assert_eq!(per_iteration % 10, 0);
        // Running out of fuel while throwing and catching still traps.
        store.set_fuel(consumed_10 / 2).unwrap();
        let error = spin.call(&mut store, 10).unwrap_err();
        assert_eq!(error.as_trap_code(), Some(TrapCode::OutOfFuel));
        // A resumable call that runs out of fuel resumes with the correct result.
        store.set_fuel(consumed_10 / 2).unwrap();
        let mut call = spin.call_resumable(&mut store, 10).unwrap();
        let result = loop {
            match call {
                TypedResumableCall::Finished(result) => break result,
                TypedResumableCall::OutOfFuel(invocation) => {
                    store.set_fuel(consumed_10 / 4).unwrap();
                    call = invocation.resume(&mut store).unwrap();
                }
                TypedResumableCall::HostTrap(_) => panic!("unexpected host trap"),
            }
        };
        assert_eq!(result, 10);
    }
}

#[test]
fn recursion_limit_applies_while_unwinding() {
    for mode in MODES {
        let mut config = config(mode);
        config.set_max_recursion_depth(64);
        let (mut store, instance) = instantiate(&config, UNWIND);
        let deep = typed::<i32, i32>(&store, &instance, "deep");
        assert_eq!(deep.call(&mut store, 50).unwrap(), 50);
        let error = deep.call(&mut store, 100).unwrap_err();
        assert_eq!(error.as_trap_code(), Some(TrapCode::StackOverflow));
        // Unwinding released all frames of the caught exceptions.
        for _ in 0..10 {
            assert_eq!(deep.call(&mut store, 60).unwrap(), 60);
        }
    }
}

#[test]
fn malformed_exception_constructs_are_rejected() {
    let cases = [
        // `throw` with an out of bounds tag index.
        (
            Level::Body,
            r#"(module (tag (param i32)) (func (export "f") (throw 1 (i32.const 0))))"#,
        ),
        // `catch` with an out of bounds tag index.
        (
            Level::Body,
            r#"(module (tag) (func (export "f") (block (try_table (catch 1 0)))))"#,
        ),
        // `catch` with an out of bounds label.
        (
            Level::Body,
            r#"(module (tag) (func (export "f") (try_table (catch 0 3))))"#,
        ),
        // `catch` whose label does not take the tag payload.
        (
            Level::Body,
            r#"(module (tag (param i32)) (func (export "f") (block (result i64) (try_table (catch 0 0)) (i64.const 0)) (drop)))"#,
        ),
        // `throw` with a mistyped payload.
        (
            Level::Body,
            r#"(module (tag (param i32)) (func (export "f") (throw 0 (i64.const 0))))"#,
        ),
        // Tag type with results.
        (
            Level::Module,
            "(module (type (func (result i32))) (tag (type 0)))",
        ),
        // Tag type index out of bounds.
        (Level::Module, "(module (type (func)) (tag (type 1)))"),
    ];
    for mode in MODES {
        for (level, case) in cases {
            let error = assert_rejected(&config(mode), mode, level, case);
            assert!(
                matches!(error.kind(), ErrorKind::Wasm(_) | ErrorKind::Translation(_)),
                "{case}: {error}"
            );
        }
    }
}

#[test]
fn unsupported_exception_forms_are_rejected() {
    let cases = [
        // `catch_ref`, `catch_all` and `catch_all_ref` clauses.
        (
            Level::Body,
            r#"(module (tag) (func (export "f") (block (result exnref) (try_table (catch_ref 0 0)) (unreachable)) (drop)))"#,
            "catch_ref",
        ),
        (
            Level::Body,
            r#"(module (func (export "f") (block (try_table (catch_all 0)))))"#,
            "catch_all",
        ),
        (
            Level::Body,
            r#"(module (func (export "f") (block (result exnref) (try_table (catch_all_ref 0)) (unreachable)) (drop)))"#,
            "catch_all_ref",
        ),
        // `throw_ref`.
        (
            Level::Module,
            "(module (func (param exnref) (throw_ref (local.get 0))))",
            "exnref",
        ),
        (
            Level::Body,
            r#"(module (func (export "f") (throw_ref (ref.null exn))))"#,
            "exnref",
        ),
        // `exnref` in various positions.
        (
            Level::Body,
            r#"(module (func (export "f") (local exnref)))"#,
            "exnref",
        ),
        (
            Level::Module,
            "(module (func (result exnref) (ref.null exn)))",
            "exnref",
        ),
        (
            Level::Body,
            r#"(module (func (export "f") (drop (ref.null exn))))"#,
            "exnref",
        ),
        (
            Level::Body,
            r#"(module (func (export "f") (block (result exnref) (ref.null exn)) (drop)))"#,
            "exnref",
        ),
        (
            Level::Body,
            r#"(module (func (export "f") (select (result exnref) (ref.null exn) (ref.null exn) (i32.const 0)) (drop)))"#,
            "exnref",
        ),
        (
            Level::Module,
            "(module (global exnref (ref.null exn)))",
            "exnref",
        ),
        (Level::Module, "(module (table 1 exnref))", "exnref"),
        (
            Level::Module,
            r#"(module (import "m" "g" (global exnref)))"#,
            "exnref",
        ),
        (Level::Module, "(module (tag (param exnref)))", "exnref"),
        // Imported and exported tags.
        (
            Level::Module,
            r#"(module (import "m" "t" (tag)))"#,
            "tag import",
        ),
        (
            Level::Module,
            r#"(module (tag (export "t")))"#,
            "tag export",
        ),
    ];
    for mode in MODES {
        for (level, case, form) in cases {
            let error = assert_rejected(&config(mode), mode, level, case);
            let message = error.to_string();
            assert!(
                matches!(error.kind(), ErrorKind::Translation(_)),
                "{case}: {message}"
            );
            assert!(
                message.contains(form) || message.contains("unsupported Wasm value type"),
                "{case}: {message}"
            );
        }
    }
}

#[test]
fn legacy_exception_instructions_are_rejected() {
    let case = r#"(module (tag) (func (export "f") try throw 0 catch 0 end))"#;
    for mode in MODES {
        let error = assert_rejected(&config(mode), mode, Level::Body, case);
        assert!(
            matches!(error.kind(), ErrorKind::Wasm(_) | ErrorKind::Translation(_)),
            "{error}"
        );
        assert!(
            error.to_string().contains("legacy exception")
                || error.to_string().contains("not enabled"),
            "{error}"
        );
    }
}

#[test]
fn exceptions_are_disabled_by_default() {
    let cases = [
        (Level::Module, "(module (tag))"),
        (Level::Body, r#"(module (func (export "f") (try_table)))"#),
        (
            Level::Body,
            r#"(module (func (export "f") (block (try_table (catch_all 0)))))"#,
        ),
        (Level::Module, r#"(module (import "m" "t" (tag)))"#),
        (
            Level::Body,
            r#"(module (func (export "f") (local exnref)))"#,
        ),
    ];
    for mode in MODES {
        let mut config = Config::default();
        config.compilation_mode(mode);
        for (level, case) in cases {
            let error = assert_rejected(&config, mode, level, case);
            assert!(
                error.to_string().contains("not enabled")
                    || error.to_string().contains("not supported"),
                "{case}: {error}"
            );
        }
    }
}

#[test]
fn enabled_exceptions_keep_other_behavior() {
    // A module without exception constructs behaves the same with and without the opt-in.
    let wat = r#"
        (module
            (func (export "fib") (param i32) (result i32)
                (if (result i32) (i32.lt_u (local.get 0) (i32.const 2))
                    (then (local.get 0))
                    (else
                        (i32.add
                            (call 0 (i32.sub (local.get 0) (i32.const 1)))
                            (call 0 (i32.sub (local.get 0) (i32.const 2)))
                        )
                    )
                )
            )
        )
    "#;
    for mode in MODES {
        for enabled in [false, true] {
            let mut config = config(mode);
            config.wasm_exceptions(enabled);
            let (mut store, instance) = instantiate(&config, wat);
            let fib = typed::<i32, i32>(&store, &instance, "fib");
            assert_eq!(fib.call(&mut store, 20).unwrap(), 6765);
        }
    }
}

#[test]
fn unchecked_modules_reject_unsupported_forms() {
    let cases = [
        "(module (func (export \"f\") (block (try_table (catch_all 0)))))",
        "(module (func (export \"f\") (local exnref)))",
        "(module (import \"m\" \"t\" (tag)))",
    ];
    for mode in MODES {
        let engine = Engine::new(&config(mode));
        for case in cases {
            let wasm = wat::parse_str(case).unwrap();
            // SAFETY: the inputs are valid Wasm with the `exception-handling` proposal.
            let result = unsafe { Module::new_unchecked(&engine, &wasm) };
            let Ok(module) = result else { continue };
            // Lazy modes defer translation, so the first call must fail instead.
            let mut store = Store::new(&engine, ());
            let linker = <Linker<()>>::new(&engine);
            let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
            let func = instance
                .exports(&store)
                .find_map(|export| export.into_func());
            if let Some(func) = func {
                assert!(func.call(&mut store, &[], &mut []).is_err(), "{case}");
            }
        }
    }
}

#[cfg(feature = "simd")]
#[test]
fn v128_payloads_keep_values() {
    use wasmi::V128;
    let wat = r#"
        (module
            (tag $e (param i32 v128 i64))
            (func (export "roundtrip") (param i32 v128 i64) (result i32 v128 i64)
                (block $h (result i32 v128 i64)
                    (try_table (catch $e $h)
                        (local.get 0) (local.get 1) (local.get 2)
                        (throw $e)
                    )
                    (unreachable)
                )
            )
        )
    "#;
    for mode in MODES {
        let (mut store, instance) = instantiate(&config(mode), wat);
        let roundtrip = typed::<(i32, V128, i64), (i32, V128, i64)>(&store, &instance, "roundtrip");
        let value = V128::from(0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10_u128);
        let (a, b, c) = roundtrip.call(&mut store, (1, value, -2)).unwrap();
        assert_eq!((a, b.as_u128(), c), (1, value.as_u128(), -2));
    }
}
