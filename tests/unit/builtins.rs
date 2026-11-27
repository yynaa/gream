use crate::builtins::__builtin__::gleam::{Result as GleamResult, *};

#[test]
fn lists_round_trip_as_real_gleam_lists() {
    with_results(|ctx| {
        for elements in [vec![], vec![1_i64, 2, 3]] {
            ctx.globals().set("input", List(elements.clone())).unwrap();
            assert!(ctx.eval::<bool, _>("input instanceof gleam.List").unwrap());
            assert_eq!(
                ctx.eval::<Vec<i64>, _>("input.toArray()").unwrap(),
                elements
            );
            let decoded: List<i64> = ctx.eval("input").unwrap();
            assert_eq!(decoded.0, elements);
        }
        let nested: List<List<i64>> = ctx
            .eval("gleam.toList([gleam.toList([1]), gleam.toList([])])")
            .unwrap();
        assert_eq!(nested.0, vec![List(vec![1]), List(vec![])]);
        let empty: List<i64> = ctx.eval("gleam.List$Empty$const").unwrap();
        ctx.globals().set("input", empty).unwrap();
        assert!(
            ctx.eval::<bool, _>("input === gleam.List$Empty$const")
                .unwrap()
        );
    });
}

#[test]
fn rejects_invalid_and_cyclic_lists() {
    with_results(|ctx| {
        for source in [
            "[]",
            "({head: 1, tail: null})",
            "new gleam.NonEmpty(1, [])",
            "gleam.toList(['wrong type'])",
            "(() => { const node = new gleam.NonEmpty(1, null); node.tail = node; return node; })()",
        ] {
            assert!(ctx.eval::<List<i64>, _>(source).is_err(), "{source}");
        }
    });
}

#[test]
fn results_round_trip_as_real_gleam_results() {
    with_results(|ctx| {
        for value in [
            GleamResult(Ok(42_i64)),
            GleamResult(Err("failed".to_owned())),
        ] {
            ctx.globals().set("input", value.clone()).unwrap();
            assert!(ctx.eval::<bool, _>("gleam.Result.isResult(input)").unwrap());
            let decoded: GleamResult<i64, String> = ctx.eval("input").unwrap();
            assert_eq!(decoded, value);
        }
        assert!(
            ctx.eval::<GleamResult<(), ()>, _>("({0: undefined, isOk() { return true; }})")
                .is_err()
        );
    });
}

#[test]
fn bit_arrays_preserve_bytes_size_and_offset() {
    with_results(|ctx| {
        for (source, expected) in [
            (
                "new gleam.BitArray(new Uint8Array([]))",
                BitArray::from(vec![]),
            ),
            (
                "new gleam.BitArray(new Uint8Array([1, 255]))",
                BitArray::from(vec![1, 255]),
            ),
            (
                "new gleam.BitArray(new Uint8Array([160]), 3)",
                BitArray {
                    bytes: vec![160],
                    bit_size: 3,
                    bit_offset: 0,
                },
            ),
            (
                "new gleam.BitArray(new Uint8Array([85, 128]), 8, 1)",
                BitArray {
                    bytes: vec![85, 128],
                    bit_size: 8,
                    bit_offset: 1,
                },
            ),
        ] {
            let decoded: BitArray = ctx.eval(source).unwrap();
            assert_eq!(decoded, expected);
            ctx.globals().set("input", decoded).unwrap();
            assert!(
                ctx.eval::<bool, _>(
                    "input instanceof gleam.BitArray && input.rawBuffer instanceof Uint8Array"
                )
                .unwrap()
            );
            let round_trip: BitArray = ctx.eval("input").unwrap();
            assert_eq!(round_trip, expected);
        }
        ctx.globals()
            .set("input", BitArray::from(vec![1, 255]))
            .unwrap();
        assert_eq!(ctx.eval::<usize, _>("input.length").unwrap(), 2);
    });
}

#[test]
fn rejects_invalid_bit_arrays() {
    with_results(|ctx| {
        for source in [
            "[]",
            "({rawBuffer: new Uint8Array([]), bitSize: 0, bitOffset: 0})",
            "Object.assign(new gleam.BitArray(new Uint8Array([1])), {bitSize: 9})",
            "Object.assign(new gleam.BitArray(new Uint8Array([1])), {bitSize: 1.5})",
            "Object.assign(new gleam.BitArray(new Uint8Array([1])), {bitOffset: 0.5})",
        ] {
            assert!(ctx.eval::<BitArray, _>(source).is_err(), "{source}");
        }
        let invalid = BitArray {
            bytes: vec![0],
            bit_size: 9,
            bit_offset: 0,
        };
        assert!(ctx.globals().set("input", invalid).is_err());
    });
}

#[test]
fn codepoints_round_trip_as_real_gleam_codepoints() {
    with_results(|ctx| {
        for value in ['\0', 'a', 'é', '🦀', '\u{10ffff}'] {
            ctx.globals().set("input", UtfCodepoint(value)).unwrap();
            assert!(
                ctx.eval::<bool, _>("input instanceof gleam.UtfCodepoint")
                    .unwrap()
            );
            assert_eq!(ctx.eval::<u32, _>("input.value").unwrap(), value as u32);
            assert_eq!(
                ctx.eval::<String, _>("String.fromCodePoint(input.value)")
                    .unwrap(),
                value.to_string()
            );
            let decoded: UtfCodepoint = ctx.eval("input").unwrap();
            assert_eq!(decoded.0, value);
        }
        for source in [
            "'a'",
            "({value: 97})",
            "new gleam.UtfCodepoint(-1)",
            "new gleam.UtfCodepoint(1.5)",
            "new gleam.UtfCodepoint(0xD800)",
            "new gleam.UtfCodepoint(0x110000)",
        ] {
            assert!(ctx.eval::<UtfCodepoint, _>(source).is_err(), "{source}");
        }
    });
}

#[test]
fn runtime_registers_constructors_for_both_conversion_directions() {
    let source = format!(
        "{}\n{}",
        include_str!("../fixtures/prelude.mjs"),
        r#"
        export const gream__builtins = {Empty, NonEmpty, List$Empty$const, Ok, Error, BitArray, UtfCodepoint};
        export const test_api = {
            echo(list, bits, codepoint, result) {
                if (!(list instanceof List) || !(bits instanceof BitArray)
                    || !(codepoint instanceof UtfCodepoint) || !(result instanceof Result)) {
                    throw new globalThis.Error('invalid Gleam representation');
                }
                return [list, bits, codepoint, result];
            }
        };
    "#
    );
    let runtime = crate::runtime::Runtime::new(&source).unwrap();
    let returned: Tuple4<List<i64>, BitArray, UtfCodepoint, GleamResult<i64, String>> = runtime
        .call(
            "test_api",
            "echo",
            (
                List(vec![1, 2]),
                BitArray::from(vec![255]),
                UtfCodepoint('🦀'),
                GleamResult::<i64, String>(Ok(42)),
            ),
        )
        .unwrap();
    assert_eq!(
        returned.0,
        (
            List(vec![1, 2]),
            BitArray::from(vec![255]),
            UtfCodepoint('🦀'),
            GleamResult(Ok(42))
        )
    );
}

macro_rules! tuple_round_trip {
    ($test:ident, $tuple:ty, $expected:expr) => {
        #[test]
        fn $test() {
            with_results(|ctx| {
                let value: $tuple = $expected.into();
                ctx.globals().set("tuple", value).unwrap();
                assert!(ctx.eval::<bool, _>("Array.isArray(tuple)").unwrap());
                let decoded: $tuple = ctx.eval("tuple").unwrap();
                assert_eq!(decoded.0, $expected);
            });
        }
    };
}

tuple_round_trip!(tuple2_round_trip, Tuple2<i64, i64>, (1, 2));
tuple_round_trip!(tuple3_round_trip, Tuple3<i64, i64, i64>, (1, 2, 3));
tuple_round_trip!(tuple4_round_trip, Tuple4<i64, i64, i64, i64>, (1, 2, 3, 4));
tuple_round_trip!(tuple5_round_trip, Tuple5<i64, i64, i64, i64, i64>, (1, 2, 3, 4, 5));
tuple_round_trip!(tuple6_round_trip, Tuple6<i64, i64, i64, i64, i64, i64>, (1, 2, 3, 4, 5, 6));
tuple_round_trip!(tuple7_round_trip, Tuple7<i64, i64, i64, i64, i64, i64, i64>, (1, 2, 3, 4, 5, 6, 7));
tuple_round_trip!(tuple8_round_trip, Tuple8<i64, i64, i64, i64, i64, i64, i64, i64>, (1, 2, 3, 4, 5, 6, 7, 8));
tuple_round_trip!(tuple9_round_trip, Tuple9<i64, i64, i64, i64, i64, i64, i64, i64, i64>, (1, 2, 3, 4, 5, 6, 7, 8, 9));

#[test]
fn decodes_result_with_nested_tuple_and_list() {
    with_results(|ctx| {
        let result: GleamResult<Tuple2<Tuple2<i64, String>, List<i64>>, String> = ctx
            .eval("new gleam.Ok([[42, 'name'], gleam.toList([1, 2, 3])])")
            .unwrap();
        let (inner, list) = result.0.unwrap().0;
        assert_eq!(inner.0, (42, "name".into()));
        assert_eq!(list.0, vec![1, 2, 3]);
    });
}

#[test]
fn rejects_invalid_tuples() {
    with_results(|ctx| {
        for source in [
            "null",
            "({0: 1, 1: 2, length: 2})",
            "[]",
            "[1]",
            "[1, 2, 3]",
            "[1, 'wrong type']",
        ] {
            assert!(ctx.eval::<Tuple2<i64, i64>, _>(source).is_err(), "{source}");
        }
    });
}

fn with_results(test: impl FnOnce(rquickjs::Ctx<'_>)) {
    let runtime = rquickjs::Runtime::new().unwrap();
    let context = rquickjs::Context::full(&runtime).unwrap();
    context.with(|ctx| {
        // Snapshot of the project's generated prelude: tests use real Gleam classes.
        let (module, promise) = rquickjs::Module::declare(
            ctx.clone(),
            "prelude",
            include_str!("../fixtures/prelude.mjs"),
        )
        .unwrap()
        .eval()
        .unwrap();
        promise.finish::<()>().unwrap();
        let namespace = module.namespace().unwrap();
        ctx.globals()
            .set("__gream_builtins", namespace.clone())
            .unwrap();
        ctx.globals().set("gleam", namespace).unwrap();
        test(ctx);
    });
}

#[test]
fn decodes_both_result_variants() {
    with_results(|ctx| {
        let success: GleamResult<i64, String> = ctx.eval("new gleam.Ok(42)").unwrap();
        assert_eq!(success.0, Ok(42));
        let failure: GleamResult<i64, String> = ctx.eval("new gleam.Error('failed')").unwrap();
        assert_eq!(failure.0, Err("failed".into()));
        let nil: GleamResult<(), String> = ctx.eval("new gleam.Ok(undefined)").unwrap();
        assert_eq!(nil.0, Ok(()));
    });
}

#[test]
fn decodes_nested_results() {
    with_results(|ctx| {
        let result: GleamResult<GleamResult<i64, String>, String> =
            ctx.eval("new gleam.Ok(new gleam.Error('inner'))").unwrap();
        assert_eq!(result.0.unwrap().0, Err("inner".into()));
    });
}

#[test]
fn reports_invalid_values_and_payloads_as_conversion_errors() {
    with_results(|ctx| {
        for source in [
            "null",
            "({})",
            "new gleam.Ok('not an integer')",
            "new gleam.Error(42)",
        ] {
            assert!(ctx.eval::<GleamResult<i64, String>, _>(source).is_err());
        }
    });
}
