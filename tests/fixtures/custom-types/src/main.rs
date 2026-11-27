gream::include_generated!("custom");

use gleam::conversion_fixture::custom::*;
use rquickjs::{Context, Ctx, FromJs, IntoJs, Module, Object, Runtime, Value};

fn round_trip<T>(ctx: &Ctx<'_>, source: &str)
where
    T: for<'js> FromJs<'js> + for<'js> IntoJs<'js>,
{
    let original: Object = ctx.eval(source).unwrap();
    let native = T::from_js(ctx, original.clone().into_value()).unwrap();
    ctx.globals().set("original", original).unwrap();
    ctx.globals().set("converted", native).unwrap();
    assert!(
        ctx.eval::<bool, _>("gleam_runtime.isEqual(original, converted)")
            .unwrap(),
        "{source}"
    );
    assert!(
        ctx.eval::<bool, _>("converted instanceof original.constructor")
            .unwrap(),
        "{source}"
    );
}

struct IntoOnly(&'static str);
impl<'js> IntoJs<'js> for IntoOnly {
    fn into_js(self, ctx: &Ctx<'js>) -> rquickjs::Result<Value<'js>> {
        self.0.into_js(ctx)
    }
}

struct FromOnly(String);
impl<'js> FromJs<'js> for FromOnly {
    fn from_js(ctx: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
        String::from_js(ctx, value).map(Self)
    }
}

fn main() {
    let runtime = gream::Runtime::new(gream::include_bundle!()).unwrap();
    assert_eq!(zero(&runtime).unwrap(), 7);
    assert_eq!(
        identity(&runtime, "forwarded".to_owned()).unwrap(),
        "forwarded"
    );
    assert_eq!(pair(&runtime, 12, 34).unwrap().0, (12, 34));

    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        Module::declare(ctx.clone(), "prelude.mjs", include_str!("../../prelude.mjs")).unwrap();
        Module::declare(ctx.clone(), "gleam.mjs", "export * from './prelude.mjs';").unwrap();
        let (module, promise) = Module::declare(ctx.clone(), "custom.mjs", include_str!("../custom.mjs")).unwrap().eval().unwrap();
        promise.finish::<()>().unwrap();
        let namespace = module.namespace().unwrap();
        let modules = Object::new(ctx.clone()).unwrap();
        modules.set("conversion_fixture__custom", namespace.clone()).unwrap();
        ctx.globals().set("__gream_modules", modules).unwrap();
        ctx.globals().set("fixture", namespace).unwrap();
        let (prelude, promise) = Module::declare(ctx.clone(), "entry.mjs", "export * from './prelude.mjs';").unwrap().eval().unwrap();
        promise.finish::<()>().unwrap();
        let prelude = prelude.namespace().unwrap();
        ctx.globals().set("__gream_builtins", prelude.clone()).unwrap();
        ctx.globals().set("gleam_runtime", prelude).unwrap();

        round_trip::<Record>(&ctx, "fixture.Record$Record('hello', 42)");
        round_trip::<Choice<i64>>(&ctx, "fixture.Choice$One(42)");
        round_trip::<Choice<i64>>(&ctx, "fixture.Choice$Mixed(1, 2, 'label')");
        round_trip::<Choice<i64>>(&ctx, "fixture.Choice$Nothing()");
        assert!(ctx.eval::<bool, _>("original === converted").unwrap());
        round_trip::<EmptyRecord>(&ctx, "fixture.EmptyRecord$EmptyRecord()");
        assert!(ctx.eval::<bool, _>("original === converted").unwrap());
        round_trip::<Wrapper<String>>(&ctx, "fixture.Wrapper$Wrapper('generic')");
        round_trip::<RustNames>(&ctx, "fixture.RustNames$RustNames(1, 'keyword', 'ctx', 2)");
        round_trip::<Large>(&ctx, "fixture.Large$Large(0, 1, 2, 3, 4, 5, 6, 7, 8, 9)");
        round_trip::<Tree<i64>>(&ctx, "fixture.Tree$Branch(gleam_runtime.toList([fixture.Tree$Leaf(1), fixture.Tree$Branch(gleam_runtime.toList([fixture.Tree$Leaf(2)]))]))");

        let value = Choice::<IntoOnly>::One { param0: IntoOnly("outgoing") };
        ctx.globals().set("converted", value).unwrap();
        assert!(ctx.eval::<bool, _>("fixture.Choice$isOne(converted) && fixture.Choice$One$0(converted) === 'outgoing'").unwrap());
        let value: Choice<FromOnly> = ctx.eval("fixture.Choice$One('incoming')").unwrap();
        assert!(matches!(value, Choice::One { param0: FromOnly(value) } if value == "incoming"));

        for invalid in ["null", "({name: 'fake', count: 1})", "fixture.Choice$One(42)", "fixture.Record$Record('wrong', 'type')"] {
            assert!(ctx.eval::<Record, _>(invalid).is_err(), "{invalid}");
        }
        assert!(ctx.eval::<Choice<i64>, _>("fixture.Choice$One('wrong type')").is_err());
    });
    println!("generated custom-type conversions passed");
}
