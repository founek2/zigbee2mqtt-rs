//! Derive macros of zigbee2mqtt-rs.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, FieldsNamed, LitStr, parse_macro_input};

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

/// The named fields of a struct.
fn named_fields<'a>(input: &'a DeriveInput, derive: &str) -> syn::Result<&'a FieldsNamed> {
    match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Ok(fields),
            _ => Err(syn::Error::new_spanned(
                input,
                format!("{derive}: only structs with named fields"),
            )),
        },
        _ => Err(syn::Error::new_spanned(
            input,
            format!("{derive}: only structs with named fields"),
        )),
    }
}

fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let fields = named_fields(input, "EnvOverride")?;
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
            }
        }
        let key = key_of(field)?;
        Ok((!skip).then_some(Self { key }))
    }
}

/// The key of a field in the settings: its serde name (`#[serde(rename = "..")]`, else the field
/// name).
fn key_of(field: &syn::Field) -> syn::Result<String> {
    let mut key = field.ident.as_ref().map(ToString::to_string);
    for attr in &field.attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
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
    key.ok_or_else(|| syn::Error::new_spanned(field, "unnamed field"))
}

/// Implements `crate::config::RequiresRestart` for a settings struct: whether changing the setting
/// at a path (keys relative to the struct) takes effect only after a restart (zigbee2mqtt's
/// schema `requiresRestart`). A flag on a struct or a field covers everything below it.
///
/// * `#[restart]` on a field, or on the struct (all of its settings);
/// * `#[restart(keys("a", "b"))]` on the struct: settings of zigbee2mqtt's schema that the struct
///   doesn't model (kept in `configuration.yaml` only, or in a flattened map) and that need a
///   restart there.
///
/// A key that is neither a field nor listed doesn't need a restart.
#[proc_macro_derive(RequiresRestart, attributes(restart))]
pub fn derive_requires_restart(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_restart(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The `#[restart]` / `#[restart(keys(..))]` attributes of a struct or field: (flagged, keys).
fn restart_attrs(attrs: &[syn::Attribute]) -> syn::Result<(bool, Vec<String>)> {
    let (mut flagged, mut keys) = (false, vec![]);
    for attr in attrs.iter().filter(|a| a.path().is_ident("restart")) {
        if matches!(attr.meta, syn::Meta::Path(_)) {
            flagged = true;
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("keys") {
                return Err(meta.error("RequiresRestart: expected `keys(..)`"));
            }
            let content;
            syn::parenthesized!(content in meta.input);
            let list =
                content.parse_terminated(<LitStr as syn::parse::Parse>::parse, syn::Token![,])?;
            keys.extend(list.iter().map(LitStr::value));
            Ok(())
        })?;
    }
    Ok((flagged, keys))
}

fn expand_restart(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let fields = named_fields(input, "RequiresRestart")?;
    let (whole, keys) = restart_attrs(&input.attrs)?;
    let mut arms = vec![];
    let mut any = vec![quote! { #whole }, quote! { !KEYS.is_empty() }];
    for field in &fields.named {
        let (flagged, field_keys) = restart_attrs(&field.attrs)?;
        if !field_keys.is_empty() {
            return Err(syn::Error::new_spanned(
                field,
                "RequiresRestart: `keys(..)` belongs on the struct",
            ));
        }
        let key = key_of(field)?;
        let ty = &field.ty;
        let below = quote! {
            <#ty as crate::config::RequiresRestart>::requires_restart(rest)
        };
        arms.push(quote! { #key => #flagged || #below, });
        any.push(quote! {
            #flagged || <#ty as crate::config::RequiresRestart>::requires_restart(&[])
        });
    }
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics crate::config::RequiresRestart for #name #ty_generics #where_clause {
            fn requires_restart(path: &[&str]) -> bool {
                const KEYS: &[&str] = &[#(#keys),*];
                if #whole {
                    return true;
                }
                let Some((key, rest)) = path.split_first() else {
                    return #(#any)||*;
                };
                match *key {
                    #(#arms)*
                    other => KEYS.contains(&other),
                }
            }
        }
    })
}
