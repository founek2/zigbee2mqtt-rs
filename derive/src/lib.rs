//! Derive macros of zigbee2mqtt-rs.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, LitStr, parse_macro_input};

/// Implements `crate::config::EnvField` for a settings struct: each field is overridden by the
/// variable `ZIGBEE2MQTT_CONFIG_<PATH>_<FIELD>` (zigbee2mqtt's naming: the setting's path,
/// upper case, joined by `_`). A field whose type is another settings struct recurses into it.
///
/// The key of a field is its serde name (`#[serde(rename = "..")]`, else the field name).
/// `#[env(skip)]` leaves a field out (maps of per-device settings, ...).
#[proc_macro_derive(EnvOverride, attributes(env))]
pub fn derive_env_override(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "EnvOverride: only structs with named fields",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            input,
            "EnvOverride: only structs with named fields",
        ));
    };
    let mut applies = vec![];
    for field in &fields.named {
        let Some(attrs) = FieldAttrs::of(field)? else {
            continue;
        };
        let ident = &field.ident;
        let key = attrs.key;
        applies.push(quote! {
            path.push(#key);
            let applied = crate::config::EnvField::apply_env(&mut self.#ident, env, path);
            path.pop();
            applied?;
        });
    }
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics crate::config::EnvField for #name #ty_generics #where_clause {
            fn apply_env(
                &mut self,
                env: &mut crate::config::EnvOverrides,
                path: &mut ::std::vec::Vec<&'static str>,
            ) -> ::anyhow::Result<()> {
                #(#applies)*
                Ok(())
            }
        }
    })
}

struct FieldAttrs {
    key: String,
}

impl FieldAttrs {
    /// `None`: `#[env(skip)]`.
    fn of(field: &syn::Field) -> syn::Result<Option<Self>> {
        let mut key = field.ident.as_ref().map(ToString::to_string);
        let mut skip = false;
        for attr in &field.attrs {
            if attr.path().is_ident("env") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("skip") {
                        skip = true;
                        Ok(())
                    } else {
                        Err(meta.error("EnvOverride: expected `skip`"))
                    }
                })?;
            } else if attr.path().is_ident("serde") {
                // only `rename` matters here; everything else belongs to serde
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") && meta.input.peek(syn::Token![=]) {
                        key = Some(meta.value()?.parse::<LitStr>()?.value());
                    } else if meta.input.peek(syn::Token![=]) {
                        meta.value()?.parse::<syn::Expr>()?;
                    } else if meta.input.peek(syn::token::Paren) {
                        meta.parse_nested_meta(|nested| {
                            if nested.input.peek(syn::Token![=]) {
                                nested.value()?.parse::<syn::Expr>()?;
                            }
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
            }
        }
        let key =
            key.ok_or_else(|| syn::Error::new_spanned(field, "EnvOverride: unnamed field"))?;
        Ok((!skip).then_some(Self { key }))
    }
}
