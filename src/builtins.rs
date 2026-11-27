pub mod __builtin__ {
    pub mod gleam {
        /// JavaScript numbers preserve integers exactly only within ±(2^53 - 1).
        pub type Int = std::primitive::i64;
        pub type String = std::string::String;
        fn constructor<'js>(
            ctx: &rquickjs::Ctx<'js>,
            name: &str,
        ) -> rquickjs::Result<rquickjs::function::Constructor<'js>> {
            let builtins: rquickjs::Object = ctx.globals().get("__gream_builtins")?;
            builtins.get(name)
        }

        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct List<A>(pub std::vec::Vec<A>);

        impl<A> From<std::vec::Vec<A>> for List<A> {
            fn from(value: std::vec::Vec<A>) -> Self {
                Self(value)
            }
        }

        impl<A> From<List<A>> for std::vec::Vec<A> {
            fn from(value: List<A>) -> Self {
                value.0
            }
        }

        impl<'js, A: rquickjs::FromJs<'js>> rquickjs::FromJs<'js> for List<A> {
            fn from_js(
                ctx: &rquickjs::Ctx<'js>,
                value: rquickjs::Value<'js>,
            ) -> rquickjs::Result<Self> {
                let empty = constructor(ctx, "Empty")?;
                let nonempty = constructor(ctx, "NonEmpty")?;
                let mut node = rquickjs::Object::from_js(ctx, value)?;
                let mut elements = std::vec::Vec::new();
                let mut visited = std::collections::HashSet::new();
                while !node.is_instance_of(&empty) {
                    if !node.is_instance_of(&nonempty) || !visited.insert(node.as_value().clone()) {
                        return Err(rquickjs::Error::new_from_js("object", "Gleam List"));
                    }
                    elements.push(node.get("head")?);
                    node = node.get("tail")?;
                }
                Ok(Self(elements))
            }
        }

        impl<'js, A: rquickjs::IntoJs<'js>> rquickjs::IntoJs<'js> for List<A> {
            fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Value<'js>> {
                let builtins: rquickjs::Object = ctx.globals().get("__gream_builtins")?;
                let mut tail: rquickjs::Object = builtins.get("List$Empty$const")?;
                let nonempty = constructor(ctx, "NonEmpty")?;
                for head in self.0.into_iter().rev() {
                    tail = nonempty.construct((head, tail))?;
                }
                Ok(tail.into_value())
            }
        }

        macro_rules! define_tuple {
            ($name:ident, $length:literal, $($element:ident: $index:tt),+) => {
                #[derive(Debug, Clone, PartialEq, Eq, Hash)]
                pub struct $name<$($element),+>(pub ($($element,)+));

                impl<$($element),+> From<($($element,)+)> for $name<$($element),+> {
                    fn from(value: ($($element,)+)) -> Self {
                        Self(value)
                    }
                }

                impl<$($element),+> From<$name<$($element),+>> for ($($element,)+) {
                    fn from(value: $name<$($element),+>) -> Self {
                        value.0
                    }
                }

                impl<'js, $($element: rquickjs::FromJs<'js>),+> rquickjs::FromJs<'js>
                    for $name<$($element),+>
                {
                    fn from_js(
                        ctx: &rquickjs::Ctx<'js>,
                        value: rquickjs::Value<'js>,
                    ) -> rquickjs::Result<Self> {
                        let array = rquickjs::Array::from_js(ctx, value)?;
                        if array.len() != $length {
                            return Err(rquickjs::Error::new_from_js_message(
                                "array",
                                stringify!($name),
                                format!("expected {} elements, got {}", $length, array.len()),
                            ));
                        }
                        Ok(Self(($(array.get($index)?,)+)))
                    }
                }

                impl<'js, $($element: rquickjs::IntoJs<'js>),+> rquickjs::IntoJs<'js>
                    for $name<$($element),+>
                {
                    fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Value<'js>> {
                        let array = rquickjs::Array::new(ctx.clone())?;
                        $(array.set($index, self.0.$index)?;)+
                        Ok(array.into_value())
                    }
                }
            };
        }

        define_tuple!(Tuple2, 2, A: 0, B: 1);
        define_tuple!(Tuple3, 3, A: 0, B: 1, C: 2);
        define_tuple!(Tuple4, 4, A: 0, B: 1, C: 2, D: 3);
        define_tuple!(Tuple5, 5, A: 0, B: 1, C: 2, D: 3, E: 4);
        define_tuple!(Tuple6, 6, A: 0, B: 1, C: 2, D: 3, E: 4, F: 5);
        define_tuple!(Tuple7, 7, A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6);
        define_tuple!(Tuple8, 8, A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7);
        define_tuple!(Tuple9, 9, A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8);

        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct Result<A, B>(pub std::result::Result<A, B>);

        impl<A, B> From<std::result::Result<A, B>> for Result<A, B> {
            fn from(value: std::result::Result<A, B>) -> Self {
                Self(value)
            }
        }

        impl<A, B> From<Result<A, B>> for std::result::Result<A, B> {
            fn from(value: Result<A, B>) -> Self {
                value.0
            }
        }

        impl<'js, A, B> rquickjs::FromJs<'js> for Result<A, B>
        where
            A: rquickjs::FromJs<'js>,
            B: rquickjs::FromJs<'js>,
        {
            fn from_js(
                ctx: &rquickjs::Ctx<'js>,
                value: rquickjs::Value<'js>,
            ) -> rquickjs::Result<Self> {
                let object = rquickjs::Object::from_js(ctx, value)?;
                if object.is_instance_of(constructor(ctx, "Ok")?) {
                    Ok(Self(Ok(object.get("0")?)))
                } else if object.is_instance_of(constructor(ctx, "Error")?) {
                    Ok(Self(Err(object.get("0")?)))
                } else {
                    Err(rquickjs::Error::new_from_js("object", "Gleam Result"))
                }
            }
        }

        impl<'js, A: rquickjs::IntoJs<'js>, B: rquickjs::IntoJs<'js>> rquickjs::IntoJs<'js>
            for Result<A, B>
        {
            fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Value<'js>> {
                match self.0 {
                    Ok(value) => constructor(ctx, "Ok")?.construct((value,)),
                    Err(error) => constructor(ctx, "Error")?.construct((error,)),
                }
            }
        }
        /// Encodes as `undefined`; rquickjs decodes any JavaScript value as `()`.
        pub type Nil = ();
        pub type Float = std::primitive::f64;
        /// Raw bytes plus the range of bits used by Gleam's bit array.
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct BitArray {
            pub bytes: std::vec::Vec<u8>,
            pub bit_size: usize,
            pub bit_offset: usize,
        }

        impl From<std::vec::Vec<u8>> for BitArray {
            fn from(bytes: std::vec::Vec<u8>) -> Self {
                Self {
                    bit_size: bytes.len() * 8,
                    bytes,
                    bit_offset: 0,
                }
            }
        }

        impl BitArray {
            fn valid(&self) -> bool {
                self.bit_offset < 8
                    && self
                        .bit_size
                        .checked_add(self.bit_offset)
                        .and_then(|bits| bits.checked_add(7))
                        .is_some_and(|bits| bits / 8 == self.bytes.len())
            }
        }

        impl<'js> rquickjs::FromJs<'js> for BitArray {
            fn from_js(
                ctx: &rquickjs::Ctx<'js>,
                value: rquickjs::Value<'js>,
            ) -> rquickjs::Result<Self> {
                let object = rquickjs::Object::from_js(ctx, value)?;
                if !object.is_instance_of(constructor(ctx, "BitArray")?) {
                    return Err(rquickjs::Error::new_from_js("object", "Gleam BitArray"));
                }
                let buffer: rquickjs::TypedArray<u8> = object.get("rawBuffer")?;
                let length: usize = buffer.as_object().get("length")?;
                let mut bytes = std::vec::Vec::with_capacity(length);
                for index in 0..length {
                    bytes.push(buffer.as_object().get(index.to_string())?);
                }
                let bit_size: f64 = object.get("bitSize")?;
                let bit_offset: f64 = object.get("bitOffset")?;
                if !bit_size.is_finite()
                    || bit_size < 0.0
                    || bit_size.fract() != 0.0
                    || bit_size > 9_007_199_254_740_991.0
                    || !(0.0..=7.0).contains(&bit_offset)
                    || bit_offset.fract() != 0.0
                {
                    return Err(rquickjs::Error::new_from_js("object", "Gleam BitArray"));
                }
                let result = Self {
                    bytes,
                    bit_size: bit_size as usize,
                    bit_offset: bit_offset as usize,
                };
                if !result.valid() {
                    return Err(rquickjs::Error::new_from_js("object", "Gleam BitArray"));
                }
                Ok(result)
            }
        }

        impl<'js> rquickjs::IntoJs<'js> for BitArray {
            fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Value<'js>> {
                if !self.valid() {
                    return Err(rquickjs::Error::new_into_js("BitArray", "Gleam BitArray"));
                }
                let buffer = rquickjs::TypedArray::<u8>::new(ctx.clone(), self.bytes)?;
                constructor(ctx, "BitArray")?.construct((buffer, self.bit_size, self.bit_offset))
            }
        }
        pub type Bool = std::primitive::bool;
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct UtfCodepoint(pub std::primitive::char);

        impl From<std::primitive::char> for UtfCodepoint {
            fn from(value: std::primitive::char) -> Self {
                Self(value)
            }
        }

        impl From<UtfCodepoint> for std::primitive::char {
            fn from(value: UtfCodepoint) -> Self {
                value.0
            }
        }

        impl<'js> rquickjs::FromJs<'js> for UtfCodepoint {
            fn from_js(
                ctx: &rquickjs::Ctx<'js>,
                value: rquickjs::Value<'js>,
            ) -> rquickjs::Result<Self> {
                let object = rquickjs::Object::from_js(ctx, value)?;
                if !object.is_instance_of(constructor(ctx, "UtfCodepoint")?) {
                    return Err(rquickjs::Error::new_from_js("object", "Gleam UtfCodepoint"));
                }
                let codepoint: f64 = object.get("value")?;
                if !(0.0..=0x10_FFFF as f64).contains(&codepoint) || codepoint.fract() != 0.0 {
                    return Err(rquickjs::Error::new_from_js(
                        "number",
                        "Unicode scalar value",
                    ));
                }
                std::primitive::char::from_u32(codepoint as u32)
                    .map(Self)
                    .ok_or_else(|| rquickjs::Error::new_from_js("number", "Unicode scalar value"))
            }
        }

        impl<'js> rquickjs::IntoJs<'js> for UtfCodepoint {
            fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Value<'js>> {
                constructor(ctx, "UtfCodepoint")?.construct((self.0 as u32,))
            }
        }
    }
}
