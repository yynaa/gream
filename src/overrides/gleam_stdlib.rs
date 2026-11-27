//! Rust representations of opaque Gleam standard library types.

use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

use rquickjs::{Array, Ctx, FromJs, Function, IntoJs, Object, Value, function::Constructor};

/// A Gleam dictionary backed by a Rust hash map. Keys must implement `Eq + Hash`
/// to decode a dictionary; their equality must agree with Gleam's equality.
#[derive(Debug, Clone)]
pub struct Dict<K, V>(pub HashMap<K, V>);

impl<K, V> From<HashMap<K, V>> for Dict<K, V> {
    fn from(value: HashMap<K, V>) -> Self {
        Self(value)
    }
}

impl<K, V> From<Dict<K, V>> for HashMap<K, V> {
    fn from(value: Dict<K, V>) -> Self {
        value.0
    }
}

impl<K: Eq + Hash, V: PartialEq> PartialEq for Dict<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<K: Eq + Hash, V: Eq> Eq for Dict<K, V> {}

impl<K: Hash, V: Hash> Hash for Dict<K, V> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // HashMap iteration order differs between equal maps. Combine entry
        // hashes without depending on that order.
        let mut entries = 0_u64;
        for entry in &self.0 {
            let mut entry_hasher = std::collections::hash_map::DefaultHasher::new();
            entry.hash(&mut entry_hasher);
            entries = entries.wrapping_add(std::hash::Hasher::finish(&entry_hasher));
        }
        self.0.len().hash(state);
        entries.hash(state);
    }
}

fn dict_api<'js>(ctx: &Ctx<'js>) -> rquickjs::Result<Object<'js>> {
    let modules: Object = ctx.globals().get("__gream_modules")?;
    modules.get("gleam_stdlib__gleam_dict")
}

impl<'js, K: FromJs<'js> + Eq + Hash, V: FromJs<'js>> FromJs<'js> for Dict<K, V> {
    fn from_js(ctx: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
        let to_list: Function = dict_api(ctx)?.get("to_list")?;
        let mut node: Object = to_list.call((value,))?;
        let builtins: Object = ctx.globals().get("__gream_builtins")?;
        let empty: Constructor = builtins.get("Empty")?;
        let nonempty: Constructor = builtins.get("NonEmpty")?;
        let mut map = HashMap::new();
        while !node.is_instance_of(&empty) {
            if !node.is_instance_of(&nonempty) {
                return Err(rquickjs::Error::new_from_js("object", "Gleam List"));
            }
            let pair: Array = node.get("head")?;
            map.insert(pair.get(0)?, pair.get(1)?);
            node = node.get("tail")?;
        }
        Ok(Self(map))
    }
}

impl<'js, K: IntoJs<'js>, V: IntoJs<'js>> IntoJs<'js> for Dict<K, V> {
    fn into_js(self, ctx: &Ctx<'js>) -> rquickjs::Result<Value<'js>> {
        let builtins: Object = ctx.globals().get("__gream_builtins")?;
        let nonempty: Constructor = builtins.get("NonEmpty")?;
        let mut list: Object = builtins.get("List$Empty$const")?;
        for (key, value) in self.0 {
            let pair = Array::new(ctx.clone())?;
            pair.set(0, key)?;
            pair.set(1, value)?;
            list = nonempty.construct((pair, list))?;
        }
        let from_list: Function = dict_api(ctx)?.get("from_list")?;
        from_list.call((list,))
    }
}

/// A Gleam set backed by a Rust hash set. Elements must implement `Eq + Hash`
/// to decode a set; their equality must agree with Gleam's equality.
#[derive(Debug, Clone)]
pub struct Set<A>(pub HashSet<A>);

impl<A> From<HashSet<A>> for Set<A> {
    fn from(value: HashSet<A>) -> Self {
        Self(value)
    }
}

impl<A> From<Set<A>> for HashSet<A> {
    fn from(value: Set<A>) -> Self {
        value.0
    }
}

impl<A: Eq + Hash> PartialEq for Set<A> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<A: Eq + Hash> Eq for Set<A> {}

impl<A: Hash> Hash for Set<A> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut elements = 0_u64;
        for element in &self.0 {
            let mut element_hasher = std::collections::hash_map::DefaultHasher::new();
            element.hash(&mut element_hasher);
            elements = elements.wrapping_add(std::hash::Hasher::finish(&element_hasher));
        }
        self.0.len().hash(state);
        elements.hash(state);
    }
}

fn set_api<'js>(ctx: &Ctx<'js>) -> rquickjs::Result<Object<'js>> {
    let modules: Object = ctx.globals().get("__gream_modules")?;
    modules.get("gleam_stdlib__gleam_set")
}

impl<'js, A: FromJs<'js> + Eq + Hash> FromJs<'js> for Set<A> {
    fn from_js(ctx: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
        let to_list: Function = set_api(ctx)?.get("to_list")?;
        let mut node: Object = to_list.call((value,))?;
        let builtins: Object = ctx.globals().get("__gream_builtins")?;
        let empty: Constructor = builtins.get("Empty")?;
        let nonempty: Constructor = builtins.get("NonEmpty")?;
        let mut elements = HashSet::new();
        while !node.is_instance_of(&empty) {
            if !node.is_instance_of(&nonempty) {
                return Err(rquickjs::Error::new_from_js("object", "Gleam List"));
            }
            elements.insert(node.get("head")?);
            node = node.get("tail")?;
        }
        Ok(Self(elements))
    }
}

impl<'js, A: IntoJs<'js>> IntoJs<'js> for Set<A> {
    fn into_js(self, ctx: &Ctx<'js>) -> rquickjs::Result<Value<'js>> {
        let builtins: Object = ctx.globals().get("__gream_builtins")?;
        let nonempty: Constructor = builtins.get("NonEmpty")?;
        let mut list: Object = builtins.get("List$Empty$const")?;
        for element in self.0 {
            list = nonempty.construct((element, list))?;
        }
        let from_list: Function = set_api(ctx)?.get("from_list")?;
        from_list.call((list,))
    }
}

/// A handle to a Gleam decoder and its captured JavaScript state.
///
/// `A` is the type the decoder produces. The decoder can be cloned and passed
/// back to Gleam in its originating runtime, for example to `decode.run` or
/// `decode.list`. It cannot be transferred to a different JavaScript runtime.
pub struct Decoder<A> {
    // Drop the persistent value before releasing the context that owns its runtime.
    value: rquickjs::Persistent<Object<'static>>,
    context: std::rc::Rc<rquickjs::Context>,
    output: std::marker::PhantomData<fn() -> A>,
}

impl<A> Clone for Decoder<A> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            context: self.context.clone(),
            output: std::marker::PhantomData,
        }
    }
}

impl<A> std::fmt::Debug for Decoder<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Decoder")
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

impl<'js, A> FromJs<'js> for Decoder<A> {
    fn from_js(ctx: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
        let object = Object::from_js(ctx, value)?;
        let modules: Object = ctx.globals().get("__gream_modules")?;
        let decode: Object = modules.get("gleam_stdlib__gleam_dynamic_decode")?;
        // The constructor is private, but exported primitive decoders share it.
        let primitive: Object = decode.get("int")?;
        let constructor: Constructor = primitive.get("constructor")?;
        if !object.is_instance_of(constructor) {
            return Err(rquickjs::Error::new_from_js("object", "Gleam Decoder"));
        }
        let _: Function = object.get("function")?;
        let context = crate::runtime::owning_context(ctx).ok_or_else(|| {
            rquickjs::Error::new_from_js_message(
                "object",
                "Gleam Decoder",
                "Decoder conversion requires a gream Runtime",
            )
        })?;
        Ok(Self {
            value: rquickjs::Persistent::save(ctx, object),
            context,
            output: std::marker::PhantomData,
        })
    }
}

impl<'js, A> IntoJs<'js> for Decoder<A> {
    fn into_js(self, ctx: &Ctx<'js>) -> rquickjs::Result<Value<'js>> {
        // Persistent::restore checks that the destination has the same runtime.
        self.value.clone().restore(ctx)?.into_js(ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins::__builtin__::gleam::{List, Tuple2};

    #[derive(Debug, PartialEq)]
    struct TestDecodeError {
        expected: String,
        found: String,
        path: Vec<String>,
    }

    impl<'js> FromJs<'js> for TestDecodeError {
        fn from_js(ctx: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
            let object = Object::from_js(ctx, value)?;
            Ok(Self {
                expected: object.get("expected")?,
                found: object.get("found")?,
                path: object.get::<_, List<String>>("path")?.0,
            })
        }
    }

    type DecodeResult<A> = crate::builtins::__builtin__::gleam::Result<A, List<TestDecodeError>>;

    fn decoder_runtime() -> crate::runtime::Runtime {
        crate::runtime::Runtime::new(include_str!("../../tests/fixtures/decoder.mjs")).unwrap()
    }

    #[test]
    fn decoder_handles_preserve_identity_success_and_errors() {
        let runtime = decoder_runtime();
        let decoder: Decoder<i64> = runtime.call("decoder_test_api", "int_decoder", ()).unwrap();
        assert!(
            runtime
                .call::<_, bool>("decoder_test_api", "same_decoder", (decoder.clone(),))
                .unwrap()
        );
        let returned: Decoder<i64> = runtime
            .call("decoder_test_api", "echo", (decoder.clone(),))
            .unwrap();
        let success: DecodeResult<i64> = runtime
            .call(
                "gleam_stdlib__gleam_dynamic_decode",
                "run",
                (42_i64, returned),
            )
            .unwrap();
        assert_eq!(success.0, Ok(42));
        let failure: DecodeResult<i64> = runtime
            .call(
                "gleam_stdlib__gleam_dynamic_decode",
                "run",
                ("wrong", decoder.clone()),
            )
            .unwrap();
        assert_eq!(
            failure.0.unwrap_err().0,
            vec![TestDecodeError {
                expected: "Int".into(),
                found: "String".into(),
                path: vec![],
            }]
        );
    }

    #[test]
    fn decoder_handles_preserve_captured_values_and_composition() {
        let runtime = decoder_runtime();
        let captured: Decoder<String> = runtime
            .call("decoder_test_api", "captured_decoder", ("captured",))
            .unwrap();
        let success: DecodeResult<String> = runtime
            .call(
                "gleam_stdlib__gleam_dynamic_decode",
                "run",
                (123_i64, captured),
            )
            .unwrap();
        assert_eq!(success.0, Ok("captured".into()));

        let inner: Decoder<i64> = runtime.call("decoder_test_api", "int_decoder", ()).unwrap();
        let list: Decoder<List<i64>> = runtime
            .call("gleam_stdlib__gleam_dynamic_decode", "list", (inner,))
            .unwrap();
        let success: DecodeResult<List<i64>> = runtime
            .call(
                "gleam_stdlib__gleam_dynamic_decode",
                "run",
                (vec![1_i64, 2, 3], list),
            )
            .unwrap();
        assert_eq!(success.0.unwrap().0, vec![1, 2, 3]);
    }

    #[test]
    fn decoder_handles_preserve_nested_error_paths() {
        let runtime = decoder_runtime();
        let decoder: Decoder<i64> = runtime
            .call("decoder_test_api", "nested_decoder", ())
            .unwrap();
        let success: DecodeResult<i64> = runtime
            .call("decoder_test_api", "run_nested", (decoder.clone(), 42_i64))
            .unwrap();
        assert_eq!(success.0, Ok(42));
        let failure: DecodeResult<i64> = runtime
            .call("decoder_test_api", "run_nested", (decoder, "wrong"))
            .unwrap();
        assert_eq!(
            failure.0.unwrap_err().0,
            vec![TestDecodeError {
                expected: "Int".into(),
                found: "String".into(),
                path: vec!["payload".into(), "count".into()],
            }]
        );
    }

    #[test]
    fn decoder_handles_reject_fakes_and_different_runtimes() {
        let runtime = decoder_runtime();
        for function in ["fake_decoder", "broken_decoder"] {
            assert!(
                runtime
                    .call::<_, Decoder<i64>>("decoder_test_api", function, ())
                    .is_err()
            );
        }
        let decoder: Decoder<i64> = runtime.call("decoder_test_api", "int_decoder", ()).unwrap();
        let other = decoder_runtime();
        assert!(
            other
                .call::<_, Decoder<i64>>("decoder_test_api", "echo", (decoder.clone(),))
                .is_err()
        );
        assert!(
            runtime
                .call::<_, bool>("decoder_test_api", "same_decoder", (decoder,))
                .unwrap()
        );
    }

    #[test]
    fn decoder_handles_keep_the_runtime_alive_until_they_are_dropped() {
        let runtime = decoder_runtime();
        let decoder: Decoder<i64> = runtime.call("decoder_test_api", "int_decoder", ()).unwrap();
        let context = std::rc::Rc::downgrade(&decoder.context);
        drop(runtime);
        assert!(context.upgrade().is_some());
        let clone = decoder.clone();
        drop(decoder);
        assert!(context.upgrade().is_some());
        drop(clone);
        assert!(context.upgrade().is_none());
    }

    #[test]
    fn decoder_cloning_does_not_require_clone_on_its_output_type() {
        struct NotClone;
        fn assert_clone<T: Clone>() {}
        assert_clone::<Decoder<NotClone>>();
    }

    fn with_stdlib(test: impl FnOnce(Ctx<'_>)) {
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            // These modules are snapshots of the real generated standard library.
            for (name, source) in [
                ("prelude.mjs", include_str!("../../tests/fixtures/prelude.mjs")),
                (
                    "gleam_stdlib/gleam.mjs",
                    include_str!("../../tests/fixtures/gleam_stdlib/gleam.mjs"),
                ),
                (
                    "gleam_stdlib/dict.mjs",
                    include_str!("../../tests/fixtures/gleam_stdlib/dict.mjs"),
                ),
                (
                    "gleam_stdlib/gleam/option.mjs",
                    include_str!("../../tests/fixtures/gleam_stdlib/gleam/option.mjs"),
                ),
                (
                    "gleam_stdlib/gleam/dict.mjs",
                    include_str!("../../tests/fixtures/gleam_stdlib/gleam/dict.mjs"),
                ),
                (
                    "gleam_stdlib/set.mjs",
                    include_str!("../../tests/fixtures/gleam_stdlib/set.mjs"),
                ),
            ] {
                rquickjs::Module::declare(ctx.clone(), name, source).unwrap();
            }
            let (module, promise) = rquickjs::Module::declare(
                ctx.clone(),
                "entry.mjs",
                r#"
                import * as builtins from './prelude.mjs';
                import * as dict from './gleam_stdlib/gleam/dict.mjs';
                import * as set from './gleam_stdlib/set.mjs';
                export {builtins, dict, set};
            "#,
            )
            .unwrap()
            .eval()
            .unwrap();
            promise.finish::<()>().unwrap();
            let namespace = module.namespace().unwrap();
            let builtins: Object = namespace.get("builtins").unwrap();
            let dict: Object = namespace.get("dict").unwrap();
            let set: Object = namespace.get("set").unwrap();
            let modules = Object::new(ctx.clone()).unwrap();
            modules
                .set("gleam_stdlib__gleam_dict", dict.clone())
                .unwrap();
            modules.set("gleam_stdlib__gleam_set", set.clone()).unwrap();
            ctx.globals()
                .set("__gream_modules", modules)
                .unwrap();
            ctx.globals()
                .set("__gream_builtins", builtins.clone())
                .unwrap();
            ctx.globals().set("gleam", builtins).unwrap();
            ctx.globals().set("dict", dict).unwrap();
            ctx.globals().set("set", set).unwrap();
            test(ctx);
        });
    }

    #[test]
    fn empty_and_populated_dicts_round_trip() {
        with_stdlib(|ctx| {
            for map in [
                HashMap::new(),
                HashMap::from([(42_i64, "answer".to_owned()), (-7, "negative".to_owned())]),
            ] {
                ctx.globals().set("input", Dict(map.clone())).unwrap();
                assert_eq!(ctx.eval::<usize, _>("dict.size(input)").unwrap(), map.len());
                let decoded: Dict<i64, String> = ctx.eval("input").unwrap();
                assert_eq!(decoded.0, map);
            }
            assert!(
                ctx.eval::<bool, _>("dict.has_key(input, 42) && !dict.has_key(input, '42')")
                    .unwrap()
            );
            assert_eq!(
                ctx.eval::<String, _>("dict.get(input, 42)[0]").unwrap(),
                "answer"
            );
            let empty: Dict<i64, String> = ctx.eval("dict.new$()").unwrap();
            assert!(empty.0.is_empty());
        });
    }

    #[test]
    fn decodes_gleam_dicts_and_preserves_last_value_for_duplicate_keys() {
        with_stdlib(|ctx| {
            let decoded: Dict<String, i64> = ctx
                .eval("dict.from_list(gleam.toList([['name', 1], ['name', 2], ['🦀', 3]]))")
                .unwrap();
            assert_eq!(
                decoded.0,
                HashMap::from([("name".into(), 2), ("🦀".into(), 3)])
            );
        });
    }

    #[test]
    fn supports_structural_tuple_keys_and_nested_values() {
        with_stdlib(|ctx| {
            let value = Dict(HashMap::from([(
                Tuple2((42_i64, "key".to_owned())),
                Dict(HashMap::from([("nested".to_owned(), List(vec![1_i64, 2]))])),
            )]));
            ctx.globals().set("input", value.clone()).unwrap();
            assert!(
                ctx.eval::<bool, _>("dict.has_key(input, [42, 'key'])")
                    .unwrap()
            );
            let returned: Dict<Tuple2<i64, String>, Dict<String, List<i64>>> =
                ctx.eval("input").unwrap();
            assert_eq!(returned, value);
        });
    }

    #[test]
    fn reports_invalid_dicts_keys_and_values() {
        with_stdlib(|ctx| {
            for source in [
                "null",
                "({})",
                "new Map([[1, 'value']])",
                "dict.from_list(gleam.toList([['not an integer', 'value']]))",
                "dict.from_list(gleam.toList([[1, 42]]))",
            ] {
                let result = ctx.eval::<Dict<i64, String>, _>(source);
                assert!(result.is_err(), "{source}");
                if ctx.has_exception() {
                    ctx.catch();
                }
            }
        });
    }

    #[test]
    fn hash_does_not_depend_on_map_iteration_order() {
        use std::hash::Hasher;
        let first = Dict(HashMap::from([(1, "one"), (2, "two")]));
        let second = Dict(HashMap::from([(2, "two"), (1, "one")]));
        assert_eq!(first, second);
        let mut a = std::collections::hash_map::DefaultHasher::new();
        let mut b = std::collections::hash_map::DefaultHasher::new();
        first.hash(&mut a);
        second.hash(&mut b);
        assert_eq!(a.finish(), b.finish());
    }

    #[test]
    fn empty_and_populated_sets_round_trip() {
        with_stdlib(|ctx| {
            for elements in [HashSet::new(), HashSet::from([42_i64, -7])] {
                ctx.globals().set("input", Set(elements.clone())).unwrap();
                assert_eq!(
                    ctx.eval::<usize, _>("set.size(input)").unwrap(),
                    elements.len()
                );
                let decoded: Set<i64> = ctx.eval("input").unwrap();
                assert_eq!(decoded.0, elements);
            }
            assert!(
                ctx.eval::<bool, _>("set.contains(input, 42) && !set.contains(input, '42')")
                    .unwrap()
            );
            let empty: Set<i64> = ctx.eval("set.new$()").unwrap();
            assert!(empty.0.is_empty());
            let native: HashSet<i64> = Set(HashSet::from([1, 2])).into();
            assert_eq!(Set::from(native), Set(HashSet::from([2, 1])));
        });
    }

    #[test]
    fn decodes_gleam_sets_with_duplicate_and_unicode_members() {
        with_stdlib(|ctx| {
            let decoded: Set<String> = ctx
                .eval("set.from_list(gleam.toList(['name', 'name', '🦀']))")
                .unwrap();
            assert_eq!(decoded.0, HashSet::from(["name".into(), "🦀".into()]));
        });
    }

    #[test]
    fn sets_support_structural_members_and_nested_collections() {
        with_stdlib(|ctx| {
            let value = Set(HashSet::from([Tuple2((42_i64, "key".to_owned()))]));
            ctx.globals().set("input", value.clone()).unwrap();
            assert!(
                ctx.eval::<bool, _>("set.contains(input, [42, 'key'])")
                    .unwrap()
            );
            assert_eq!(
                ctx.eval::<Set<Tuple2<i64, String>>, _>("input").unwrap(),
                value
            );

            let value = Dict(HashMap::from([(
                "nested".to_owned(),
                Set(HashSet::from([1_i64, 2])),
            )]));
            ctx.globals().set("input", value.clone()).unwrap();
            assert_eq!(
                ctx.eval::<Dict<String, Set<i64>>, _>("input").unwrap(),
                value
            );

            let value = Set(HashSet::from([
                Set(HashSet::from([1_i64, 2])),
                Set(HashSet::new()),
            ]));
            ctx.globals().set("input", value.clone()).unwrap();
            assert_eq!(ctx.eval::<Set<Set<i64>>, _>("input").unwrap(), value);
        });
    }

    #[test]
    fn reports_invalid_sets_and_members() {
        with_stdlib(|ctx| {
            for source in [
                "null",
                "({})",
                "new Set([1, 2])",
                "set.from_list(gleam.toList(['not an integer']))",
            ] {
                assert!(ctx.eval::<Set<i64>, _>(source).is_err(), "{source}");
                if ctx.has_exception() {
                    ctx.catch();
                }
            }
        });
    }

    #[test]
    fn set_hash_does_not_depend_on_iteration_order() {
        use std::hash::Hasher;
        let first = Set(HashSet::from([1, 2, 3]));
        let second = Set(HashSet::from([3, 2, 1]));
        assert_eq!(first, second);
        let mut a = std::collections::hash_map::DefaultHasher::new();
        let mut b = std::collections::hash_map::DefaultHasher::new();
        first.hash(&mut a);
        second.hash(&mut b);
        assert_eq!(a.finish(), b.finish());
    }
}
