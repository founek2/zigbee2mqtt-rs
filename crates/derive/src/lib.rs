//! Derive macros of zigbee2mqtt-rs for its settings structs (`configuration.yaml`).
//!
//! <div class="warning">
//!
//! This crate is internal to [zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) and
//! is published only as a part of it. Its API can have breaking changes in any release, and its
//! versions don't follow semantic versioning. Don't depend on it directly.
//!
//! </div>
//!
//! * [`EnvOverride`]: each setting can be overridden by a `ZIGBEE2MQTT_CONFIG_*` environment
//!   variable, named as in zigbee2mqtt.
//! * [`RequiresRestart`]: whether changing a setting takes effect only after a restart
//!   (`restart_required` of zigbee2mqtt's `bridge/request/options`).
//! * [`FileOnly`]: whether only `configuration.yaml` may set a setting, not
//!   `bridge/request/options`.
//! * [`SettingsDoc`]: the settings reference of the documentation site, from the fields' doc
//!   comments.
//! * [`log_modules!`]: a crate's module paths, the namespaces `advanced.log_namespaced_levels`
//!   knows.
//!
//! The `app` crate's settings (`app::config`) derive them.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, FieldsNamed, LitStr, parse_macro_input};

mod doc;
mod modules;

/// `pub const LOG_MODULES: &[&str]`: the module path of every file of the calling crate's
/// `src/` (`zigbee2mqtt_rs_api`, `zigbee2mqtt_rs_api::bridge`, ..), the log targets its
/// records can have. Read when the crate compiles, from `CARGO_MANIFEST_DIR` and
/// `CARGO_CRATE_NAME`.
#[proc_macro]
pub fn log_modules(_input: TokenStream) -> TokenStream {
    let (Ok(dir), Ok(krate)) = (
        std::env::var("CARGO_MANIFEST_DIR"),
        std::env::var("CARGO_CRATE_NAME"),
    ) else {
        return quote! { compile_error!("log_modules!: run by Cargo"); }.into();
    };
    match modules::module_paths(&std::path::Path::new(&dir).join("src"), &krate) {
        Ok(modules) => quote! {
            /// The module paths of this crate: its log targets (`log_modules!`).
            pub const LOG_MODULES: &[&str] = &[#(#modules),*];
        }
        .into(),
        Err(e) => {
            let message = format!("log_modules!: reading src/ failed: {e}");
            quote! { compile_error!(#message); }.into()
        }
    }
}

/// Implements `crate::config::EnvField` for a settings struct: each field is overridden by the
/// variable `ZIGBEE2MQTT_CONFIG_<PATH>_<FIELD>` (zigbee2mqtt's naming: the setting's path,
/// upper case, joined by `_`). A field whose type is another settings struct recurses into it;
/// the struct's own variable (`ZIGBEE2MQTT_CONFIG_FRONTEND`, JSON) replaces it first.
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
                env.section(self, path)?;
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
    let flag = Flag {
        attr: "restart",
        derive: "RequiresRestart",
        trait_path: quote! { crate::config::RequiresRestart },
        method: quote! { requires_restart },
    };
    expand_flag(&input, &flag)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `crate::config::FileOnly` for a settings struct: whether only
/// `configuration.yaml` may set the setting at a path (keys relative to the struct), not
/// `bridge/request/options`. `#[file_only]` on a field or the struct, as `#[restart]` of
/// [`RequiresRestart`] (a flag covers everything below it, `keys(..)` names settings the
/// struct doesn't model).
#[proc_macro_derive(FileOnly, attributes(file_only))]
pub fn derive_file_only(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let flag = Flag {
        attr: "file_only",
        derive: "FileOnly",
        trait_path: quote! { crate::config::FileOnly },
        method: quote! { file_only },
    };
    expand_flag(&input, &flag)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// A flag on settings, set by an attribute on fields or structs, answered by a trait method
/// taking a path of keys.
struct Flag {
    /// The attribute (`restart`).
    attr: &'static str,
    /// The derive's name, for errors.
    derive: &'static str,
    trait_path: proc_macro2::TokenStream,
    method: proc_macro2::TokenStream,
}

/// The `#[<attr>]` / `#[<attr>(keys(..))]` attributes of a struct or field: (flagged, keys).
fn flag_attrs(attrs: &[syn::Attribute], flag: &Flag) -> syn::Result<(bool, Vec<String>)> {
    let (mut flagged, mut keys) = (false, vec![]);
    for attr in attrs.iter().filter(|a| a.path().is_ident(flag.attr)) {
        if matches!(attr.meta, syn::Meta::Path(_)) {
            flagged = true;
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("keys") {
                return Err(meta.error(format!("{}: expected `keys(..)`", flag.derive)));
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

fn expand_flag(input: &DeriveInput, flag: &Flag) -> syn::Result<proc_macro2::TokenStream> {
    let Flag {
        trait_path, method, ..
    } = flag;
    let fields = named_fields(input, flag.derive)?;
    let (whole, keys) = flag_attrs(&input.attrs, flag)?;
    let mut arms = vec![];
    let mut any = vec![quote! { #whole }, quote! { !KEYS.is_empty() }];
    for field in &fields.named {
        let (flagged, field_keys) = flag_attrs(&field.attrs, flag)?;
        if !field_keys.is_empty() {
            return Err(syn::Error::new_spanned(
                field,
                format!("{}: `keys(..)` belongs on the struct", flag.derive),
            ));
        }
        let key = key_of(field)?;
        let ty = &field.ty;
        let below = quote! {
            <#ty as #trait_path>::#method(rest)
        };
        arms.push(quote! { #key => #flagged || #below, });
        any.push(quote! {
            #flagged || <#ty as #trait_path>::#method(&[])
        });
    }
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #trait_path for #name #ty_generics #where_clause {
            fn #method(path: &[&str]) -> bool {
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

/// Implements `crate::config::SettingsDoc` for a settings struct: each field's key, doc comment
/// (written for users: it is the reference's text), type and default (from the struct's
/// `Default`). A field whose type is another settings struct recurses into it.
///
/// * `#[settings_doc(kind = "..")]` on a field: the type as the reference shows it (`pan_id`:
///   a number or `GENERATE`);
/// * `#[settings_doc(default = "..")]`: the default shown, for a setting whose default is decided
///   where it is used (JSON text, else a string);
/// * `#[settings_doc(entry = "<ieee>")]`: the key a map's entries are shown with;
/// * `#[settings_doc(own)]`: a setting of zigbee2mqtt-rs only;
/// * `#[settings_doc(env_json)]`: a struct its variable sets as a whole, as JSON;
/// * `#[settings_doc(skip)]`: left out;
/// * `#[settings_doc(unsupported("a", "b"))]` on the struct: zigbee2mqtt settings that are read
///   but have no effect.
///
/// `#[env(skip)]` on a field means no variable overrides it.
#[proc_macro_derive(SettingsDoc, attributes(settings_doc))]
pub fn derive_settings_doc(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    doc::expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
