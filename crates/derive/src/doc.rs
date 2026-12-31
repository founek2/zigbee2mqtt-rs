//! `#[derive(SettingsDoc)]`: the settings reference of the documentation site, from the fields'
//! doc comments.

use quote::quote;
use syn::{DeriveInput, LitStr};

use crate::{key_of, named_fields};

/// `#[settings_doc(..)]` of a field.
#[derive(Default)]
struct FieldDoc {
    /// the type as the reference shows it, instead of the field type's
    kind: Option<String>,
    /// the key of a map's entries (`<ieee>`), or of the keys of a flattened map
    entry: Option<String>,
    /// the default shown, for a setting whose default is decided when it is used (JSON, else a
    /// string)
    default: Option<String>,
    /// a setting of zigbee2mqtt-rs only (not in zigbee2mqtt's schema)
    own: bool,
    /// a struct whose variable takes all of it as JSON (no variable per field)
    env_json: bool,
    /// left out of the reference
    skip: bool,
}

impl FieldDoc {
    fn of(attrs: &[syn::Attribute]) -> syn::Result<Self> {
        let mut doc = Self::default();
        for attr in attrs.iter().filter(|a| a.path().is_ident("settings_doc")) {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("kind") {
                    doc.kind = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("entry") {
                    doc.entry = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("default") {
                    doc.default = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("own") {
                    doc.own = true;
                } else if meta.path.is_ident("env_json") {
                    doc.env_json = true;
                } else if meta.path.is_ident("skip") {
                    doc.skip = true;
                } else {
                    return Err(meta.error(
                        "SettingsDoc: expected `kind`, `default`, `entry`, `own`, `env_json` or `skip`",
                    ));
                }
                Ok(())
            })?;
        }
        Ok(doc)
    }
}

/// The text of the `///` comments (`#[doc = ".."]`), one leading space of each line removed.
fn doc_text(attrs: &[syn::Attribute]) -> String {
    let mut lines = vec![];
    for attr in attrs.iter().filter(|a| a.path().is_ident("doc")) {
        if let syn::Meta::NameValue(nv) = &attr.meta
            && let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = &nv.value
        {
            let line = s.value();
            lines.push(line.strip_prefix(' ').unwrap_or(&line).to_string());
        }
    }
    lines.join("\n").trim().to_string()
}

/// `#[env(skip)]` on a field: no variable overrides it.
fn env_skipped(attrs: &[syn::Attribute]) -> syn::Result<bool> {
    let mut skip = false;
    for attr in attrs.iter().filter(|a| a.path().is_ident("env")) {
        attr.parse_nested_meta(|meta| {
            skip |= meta.path.is_ident("skip");
            Ok(())
        })?;
    }
    Ok(skip)
}

/// The limits of `#[validate(range(min = .., max = ..))]` (the `validator` crate's attribute,
/// which checks them), for the reference; the attribute's other checks are left to it.
fn range(attrs: &[syn::Attribute]) -> syn::Result<(Option<syn::Expr>, Option<syn::Expr>)> {
    let (mut min, mut max) = (None, None);
    for attr in attrs.iter().filter(|a| a.path().is_ident("validate")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("range") {
                return meta.parse_nested_meta(|limit| {
                    let value: syn::Expr = limit.value()?.parse()?;
                    if limit.path.is_ident("min") {
                        min = Some(value);
                    } else if limit.path.is_ident("max") {
                        max = Some(value);
                    }
                    Ok(())
                });
            }
            // another check (`nested`, `custom(..)`): skip its arguments
            if meta.input.peek(syn::token::Paren) {
                let content;
                syn::parenthesized!(content in meta.input);
                content.parse::<proc_macro2::TokenStream>()?;
            } else if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse::<syn::Expr>()?;
            }
            Ok(())
        })?;
    }
    Ok((min, max))
}

/// `#[settings_doc(unsupported("a", "b"))]` on the struct: settings of zigbee2mqtt's schema that
/// zigbee2mqtt-rs reads but doesn't act on.
fn unsupported(attrs: &[syn::Attribute]) -> syn::Result<Vec<String>> {
    let mut keys = vec![];
    for attr in attrs.iter().filter(|a| a.path().is_ident("settings_doc")) {
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("unsupported") {
                return Err(meta.error("SettingsDoc: expected `unsupported(..)` on the struct"));
            }
            let content;
            syn::parenthesized!(content in meta.input);
            let list =
                content.parse_terminated(<LitStr as syn::parse::Parse>::parse, syn::Token![,])?;
            keys.extend(list.iter().map(LitStr::value));
            Ok(())
        })?;
    }
    Ok(keys)
}

pub(crate) fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let fields = named_fields(input, "SettingsDoc")?;
    let mut pushes = vec![];
    for field in &fields.named {
        let attrs = FieldDoc::of(&field.attrs)?;
        if attrs.skip {
            continue;
        }
        let ident = &field.ident;
        let ty = &field.ty;
        let key = key_of(field)?;
        let doc = doc_text(&field.attrs);
        let env = !env_skipped(&field.attrs)?;
        let own = attrs.own;
        let kind = match attrs.kind {
            Some(kind) => quote! { field.kind = #kind.into(); },
            None => quote! {},
        };
        let default = match attrs.default {
            Some(default) => quote! { field.default_text(#default); },
            None => quote! {},
        };
        let env_json = if attrs.env_json {
            quote! { field.env_json(); }
        } else {
            quote! {}
        };
        let entry = match attrs.entry {
            Some(entry) => quote! { field.entry(#entry); },
            None => quote! {},
        };
        let limit = |v: Option<syn::Expr>| match v {
            Some(v) => quote! { ::std::option::Option::Some((#v) as f64) },
            None => quote! { ::std::option::Option::None },
        };
        let range = match range(&field.attrs)? {
            (None, None) => quote! {},
            (min, max) => {
                let (min, max) = (limit(min), limit(max));
                quote! { field.range(#min, #max); }
            }
        };
        pushes.push(quote! {
            let mut field = crate::config::DocField::new::<#ty>(
                #key, #doc, &defaults.#ident, #env, #own,
            );
            #kind
            #default
            #env_json
            #entry
            #range
            fields.push(field);
        });
    }
    let unsupported = unsupported(&input.attrs)?;
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics crate::config::SettingsDoc for #name #ty_generics #where_clause {
            fn kind() -> ::std::string::String {
                "object".into()
            }

            fn fields() -> ::std::vec::Vec<crate::config::DocField> {
                let defaults = <Self as ::std::default::Default>::default();
                let mut fields = ::std::vec::Vec::new();
                #(#pushes)*
                const UNSUPPORTED: &[&str] = &[#(#unsupported),*];
                for key in UNSUPPORTED {
                    fields.push(crate::config::DocField::unsupported(key));
                }
                fields
            }
        }
    })
}
