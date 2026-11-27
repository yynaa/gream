use rquickjs::{
    CatchResultExt, CaughtError, Context, FromJs, Function, Module, Object, Persistent,
    Runtime as JSRuntime, function::IntoArgs,
};
use std::rc::{Rc, Weak};
use thiserror::Error;

/// A JavaScript runtime holding an evaluated Gleam bundle and its module exports.
///
/// Reuse it across generated binding calls to preserve JavaScript state.
pub struct Runtime {
    ns: Persistent<Object<'static>>,
    context: Rc<Context>,
    _runtime: JSRuntime,
}

// Runtime userdata holds a weak reference so it does not keep its own runtime alive.
#[derive(rquickjs::JsLifetime)]
struct RuntimeContext(Weak<Context>);

pub(crate) fn owning_context(ctx: &rquickjs::Ctx<'_>) -> Option<Rc<Context>> {
    ctx.userdata::<RuntimeContext>()?.0.upgrade()
}

/// An error initializing the runtime, invoking JavaScript, or converting values.
#[derive(Debug, Error)]
pub enum RuntimeError {
    /// A JavaScript engine, export lookup, or value conversion failed.
    #[error("js runtime error: {0}")]
    JSRuntimeError(#[from] rquickjs::Error),

    /// JavaScript evaluation or a function call threw an exception.
    #[error("js error: {0}")]
    JSError(String),

    /// The named export could not be retrieved as a callable function.
    #[error("function not found: {0}")]
    FunctionNotFound(String),
}

impl Runtime {
    /// Creates a runtime and evaluates a bundled Gleam JavaScript module.
    ///
    /// `bundled` should come from [`crate::include_bundle!`] or the bundle produced
    /// by [`crate::build_gleam_interface`]. It must export `gream__builtins` and the
    /// package module namespaces used by the generated bindings.
    ///
    /// # Errors
    ///
    /// Returns an error if runtime initialization, module evaluation, or builtins
    /// lookup fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # fn main() -> Result<(), gream::RuntimeError> {
    /// let bundle = std::fs::read_to_string("bundled.mjs").unwrap();
    /// let runtime = gream::Runtime::new(&bundle)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(bundled: &str) -> Result<Self, RuntimeError> {
        let rt = JSRuntime::new()?;
        let context = Rc::new(Context::full(&rt)?);
        let ns = context.with(|ctx| -> Result<_, RuntimeError> {
            ctx.store_userdata(RuntimeContext(Rc::downgrade(&context)))
                .map_err(|_| RuntimeError::JSError("could not register runtime context".into()))?;
            let (module, promise) = Module::declare(ctx.clone(), "domain", bundled)
                .catch(&ctx)
                .map_err(Self::js_err)?
                .eval()
                .catch(&ctx)
                .map_err(Self::js_err)?;
            promise.finish::<()>().catch(&ctx).map_err(Self::js_err)?;

            let ns: Object = module.namespace()?;
            let builtins: Object = ns.get("gream__builtins")?;
            ctx.globals().set("__gream_builtins", builtins)?;
            ctx.globals().set("__gream_modules", ns.clone())?;
            Ok(Persistent::save(&ctx, ns))
        })?;

        Ok(Self {
            ns,
            context,
            _runtime: rt,
        })
    }

    /// Calls an exported Gleam function and converts its result to Rust.
    ///
    /// `api` names a bundled module namespace: `<package>__<module>`, with `/`
    /// replaced by `_` in the module path. `name` is the JavaScript function export.
    /// Pass arguments as a tuple, using `()` for a function with no arguments.
    /// Arguments and the result use `rquickjs` value conversions.
    /// Generated bindings call this method with the appropriate names and types.
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeError::FunctionNotFound`] if the function export cannot be
    /// retrieved. Returns another [`RuntimeError`] if module lookup, argument or
    /// result conversion, or JavaScript execution fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # fn example(runtime: &gream::Runtime) -> Result<(), gream::RuntimeError> {
    /// let greeting: String = runtime.call("app__greetings", "hello", ("Ada",))?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn call<A, R>(&self, api: &str, name: &str, args: A) -> Result<R, RuntimeError>
    where
        A: for<'js> IntoArgs<'js>,
        R: for<'js> FromJs<'js>,
    {
        self.context.with(|ctx| -> Result<R, RuntimeError> {
            let ns = self.ns.clone().restore(&ctx)?;
            let api: Object = ns.get(api)?;
            let f: Function = api
                .get(name)
                .map_err(|_| RuntimeError::FunctionNotFound(name.to_string()))?;
            let out: R = f.call(args).catch(&ctx).map_err(Self::js_err)?;
            Ok(out)
        })
    }

    fn js_err(e: CaughtError<'_>) -> RuntimeError {
        RuntimeError::JSError(e.to_string())
    }
}
