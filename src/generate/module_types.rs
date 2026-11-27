use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::{
    generate::{
        GenerationContext, generic_from_number, safe_ident,
        types::{contains_generics, generate_gleam_type_name},
    },
    package::{
        GleamType,
        types::{ModuleType, ModuleTypeConstructor},
    },
};

pub fn generate_module_type(
    package: &str,
    module: &str,
    name: &String,
    mtype: &ModuleType,
    config: &GenerationContext,
) -> TokenStream {
    let ident_name = safe_ident(&name);
    let mut ident_name = quote! {#ident_name};

    let generics = 0..mtype.parameters;
    let generic_letters: Vec<_> = generics
        .map(|i| safe_ident(&generic_from_number(i)))
        .collect();
    let generics_quote = if generic_letters.len() > 0 {
        quote! {
            <#(#generic_letters),*>
        }
    } else {
        quote! {}
    };
    ident_name.extend(generics_quote);

    let mimpl = generate_module_type_impl(package, module, name, mtype, config);

    if mtype.constructors.len() == 1 && mtype.constructors[0].name == name.clone() {
        let Some(parameters) =
            generate_module_type_parameters(&mtype.constructors[0], config, true)
        else {
            return TokenStream::new();
        };
        return quote! {
            #[derive(Debug, Clone, Hash)]
            pub struct #ident_name #parameters

            #mimpl
        };
    }

    if mtype.constructors.is_empty() {
        return quote! {
            #[derive(Debug, Clone, Hash)]
            pub enum #ident_name {}

            #mimpl
        };
    }

    let constructors: Option<Vec<_>> = mtype
        .constructors
        .iter()
        .map(|c| generate_module_type_struct(c, config))
        .collect();
    let Some(constructors) = constructors else {
        return TokenStream::new();
    };

    quote! {
        #[derive(Debug, Clone, Hash)]
        pub enum #ident_name {
            #(#constructors),*
        }

        #mimpl
    }
}

fn generate_module_type_struct(
    constr: &ModuleTypeConstructor,
    config: &GenerationContext,
) -> Option<TokenStream> {
    let name = safe_ident(&constr.name);
    let parameters = generate_module_type_parameters(constr, config, false)?;

    let struc = quote! {
        #name #parameters
    };

    Some(struc)
}

fn generate_module_type_parameters(
    constr: &ModuleTypeConstructor,
    config: &GenerationContext,
    public: bool,
) -> Option<TokenStream> {
    let param_names: Vec<_> = constr
        .parameters
        .iter()
        .enumerate()
        .map(|(i, p)| safe_ident(&p.label.clone().unwrap_or(format!("param{}", i))))
        .collect();
    let param_types: Vec<_> = constr
        .parameters
        .iter()
        .map(|p| generate_gleam_type_name(&p.gtype, &config))
        .collect::<Option<_>>()?;

    let visibility = if public {
        quote! { pub }
    } else {
        quote! {}
    };
    let struc = quote! {
        {
            #(#visibility #param_names: #param_types),*
        }
    };

    Some(struc)
}

fn generate_module_type_impl(
    package: &str,
    module: &str,
    name: &str,
    mtype: &ModuleType,
    config: &GenerationContext,
) -> TokenStream {
    let ident = safe_ident(name);
    let generic_letters: Vec<_> = (0..mtype.parameters)
        .map(|i| safe_ident(&generic_from_number(i)))
        .collect();
    let type_name = if generic_letters.is_empty() {
        quote! { #ident }
    } else {
        quote! { #ident<#(#generic_letters),*> }
    };
    let api = format!("{}__{}", package, module.replace('/', "_"));
    let is_struct = mtype.constructors.len() == 1 && mtype.constructors[0].name == name;
    let mut from_branches = Vec::new();
    let mut into_arms = Vec::new();
    let mut field_types = Vec::new();

    for constructor in &mtype.constructors {
        let variant = safe_ident(&constructor.name);
        let rust_constructor = if is_struct {
            quote! { Self }
        } else {
            quote! { Self::#variant }
        };
        let predicate = format!("{}$is{}", name, constructor.name);
        let factory = format!("{}${}", name, constructor.name);
        let mut from_fields = Vec::new();
        let mut patterns = Vec::new();
        let mut bindings = Vec::new();
        for (index, parameter) in constructor.parameters.iter().enumerate() {
            let field = safe_ident(&parameter.label.clone().unwrap_or(format!("param{}", index)));
            let binding = format_ident!("field{}__", index);
            let getter = format!("{}${}${}", name, constructor.name, index);
            let Some(field_type) = generate_gleam_type_name(&parameter.gtype, config) else {
                return TokenStream::new();
            };
            let generics = contains_generics(&parameter.gtype, config);
            if references_type(&parameter.gtype, package, module, name) {
                // Avoid making the recursive implementation depend on itself.
                field_types.extend(generics.into_iter().map(|id| {
                    let generic = safe_ident(&generic_from_number(id));
                    quote! { #generic }
                }));
            } else if !generics.is_empty() {
                field_types.push(field_type);
            }
            from_fields.push(quote! {
                #field: {
                    let getter__: rquickjs::Function = api__.get(#getter)?;
                    getter__.call((object__.clone(),))?
                }
            });
            patterns.push(quote! { #field: #binding });
            bindings.push(binding);
        }
        let count = bindings.len();
        from_branches.push(quote! {
            let predicate__: rquickjs::Function = api__.get(#predicate)?;
            if predicate__.call::<_, bool>((object__.clone(),))? {
                return Ok(#rust_constructor { #(#from_fields),* });
            }
        });
        into_arms.push(quote! {
            #rust_constructor { #(#patterns),* } => {
                let factory__: rquickjs::Function = api__.get(#factory)?;
                let mut args__ = rquickjs::function::Args::new(ctx.clone(), #count);
                #(args__.push_arg(#bindings)?;)*
                factory__.call_arg(args__)
            }
        });
    }
    field_types.sort_by_key(TokenStream::to_string);
    field_types.dedup_by(|a, b| a.to_string() == b.to_string());
    let from_where = if field_types.is_empty() {
        quote! {}
    } else {
        quote! { where #(#field_types: rquickjs::FromJs<'js>),* }
    };
    let into_where = if field_types.is_empty() {
        quote! {}
    } else {
        quote! { where #(#field_types: rquickjs::IntoJs<'js>),* }
    };
    let from_body = if mtype.constructors.is_empty() {
        quote! { Err(rquickjs::Error::new_from_js(value.type_name(), #name)) }
    } else {
        quote! {
            let object__ = rquickjs::Object::from_js(ctx, value)?;
            let modules__: rquickjs::Object = ctx.globals().get("__gream_modules")?;
            let api__: rquickjs::Object = modules__.get(#api)?;
            #(#from_branches)*
            Err(rquickjs::Error::new_from_js("object", #name))
        }
    };
    let into_body = if mtype.constructors.is_empty() {
        quote! { match self {} }
    } else {
        quote! {
            let modules__: rquickjs::Object = ctx.globals().get("__gream_modules")?;
            let api__: rquickjs::Object = modules__.get(#api)?;
            match self { #(#into_arms),* }
        }
    };
    quote! {
        impl<'js #(, #generic_letters)*> rquickjs::FromJs<'js> for #type_name #from_where {
            fn from_js(ctx: &rquickjs::Ctx<'js>, value: rquickjs::Value<'js>) -> std::result::Result<Self, rquickjs::Error> {
                #from_body
            }
        }
        impl<'js #(, #generic_letters)*> rquickjs::IntoJs<'js> for #type_name #into_where {
            fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> std::result::Result<rquickjs::Value<'js>, rquickjs::Error> {
                #into_body
            }
        }
    }
}

fn references_type(gtype: &GleamType, package: &str, module: &str, name: &str) -> bool {
    match gtype {
        GleamType::Named(named) => {
            (named.package == package && named.module == module && named.name == name)
                || named
                    .parameters
                    .iter()
                    .any(|parameter| references_type(parameter, package, module, name))
        }
        GleamType::Tuple(tuple) => tuple
            .elements
            .iter()
            .any(|element| references_type(element, package, module, name)),
        _ => false,
    }
}
