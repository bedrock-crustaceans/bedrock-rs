//! The read of the `#[schema(..)]` lists: the keys of the JSON shape and the add-on's, into the
//! attributes of a container, a variant or a field. The list is split into entries by a
//! tokenizer (values take any grammar: paths, calls, types with commas in brackets); each
//! value the derives use is then parsed by `syn` as the key's type says. Placement is the
//! validation's (`validate::placement`), over the entries kept.

use crate::rename::RenameRule;
use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{Attribute, Error, Expr, Lit, LitStr, Result};

use super::ATTRIBUTE;
use crate::ir::attrs::{
    BoundDecl, ContainerAttrs, DefaultDecl, Entry, EraDecl, FieldAttrs, KeyKind, LimitDecl, Op,
    Place, VariantAttrs,
};
use crate::ir::component::Version;

/// The keys of the JSON shape: the names, the skips, the forms of a value and of an enum.
pub(crate) const SHAPE_KEYS: &[&str] = &[
    "rename",
    "rename_all",
    "alias",
    "default",
    "skip",
    "skip_read",
    "skip_write",
    "skip_write_if",
    "omit_empty",
    "flatten",
    "via",
    "write_with",
    "transparent",
    "untagged",
    "tag",
    "content",
    "deny_unknown_fields",
];

/// The add-on's keys: its facts (versions, Molang, getters) and the rules of its read.
pub(crate) const ADDON_KEYS: &[&str] = &[
    "since_format",
    "since_engine",
    "until_engine",
    "unknown",
    "fallback",
    "min",
    "max",
    "above",
    "below",
    "min_len",
    "max_len",
    "low_code",
    "high_code",
    "kept",
    "keys",
    "multiple_of",
    "molang",
    "molang_with",
    "check_with",
    "rule",
    "quiet",
    "after_read",
    "after_members",
    "guard",
    "unknown_with",
    "trigger",
    "read_with",
    "members",
    "absent_with",
    "read_beside",
    "tag_with",
    "required",
    "wrong_type",
    "arity",
    "missing",
    "invalid",
    "negative",
    "finite",
    "string_only",
    "iterated",
    "drop",
    "ends",
    "if_kind",
    "reads_null",
    "scope",
    "reads_absent",
    "or_kept",
    "foreign_event",
    "read_by",
    "getter",
    "era",
    "order",
];

/// A raw entry: its key's path, the tokens of its value, where it is written.
struct Raw {
    path: Vec<Ident>,
    value: Option<TokenStream>,
    span: Span,
}

/// The entries of every `#[schema(..)]` among `attrs`, in the order written, split at the commas
/// of each list's top level.
pub(crate) fn entries(attrs: &[Attribute]) -> Vec<Entry> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident(ATTRIBUTE) {
            continue;
        }
        let Ok(list) = attr.meta.require_list() else {
            out.push(Entry {
                key: String::new(),
                kind: KeyKind::Unknown,
                value: None,
                span: syn::spanned::Spanned::span(attr.path()),
            });
            continue;
        };
        out.extend(split(list.tokens.clone()).into_iter().map(from_json));
    }
    out
}

/// The raw entries of a list's tokens.
fn split(tokens: TokenStream) -> Vec<Raw> {
    let mut out = Vec::new();
    let mut current: Vec<TokenTree> = Vec::new();
    for token in tokens {
        if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
            out.extend(raw(std::mem::take(&mut current)));
        } else {
            current.push(token);
        }
    }
    out.extend(raw(current));
    out
}

/// An entry of `#[schema(..)]`: a key of one of the two sets, else unknown; a path is refused.
fn from_json(raw: Raw) -> Entry {
    let key = raw.path.last().map_or_default(ToString::to_string);
    let kind = if raw.path.len() > 1 {
        KeyKind::Pathed
    } else if SHAPE_KEYS.contains(&key.as_str()) {
        KeyKind::Shape
    } else if ADDON_KEYS.contains(&key.as_str()) {
        KeyKind::Addon
    } else {
        KeyKind::Unknown
    };
    Entry {
        key,
        kind,
        value: raw.value,
        span: raw.span,
    }
}

/// One raw entry from its tokens: `a`, `a::b`, then optionally `= value` or a `(..)` group.
fn raw(tokens: Vec<TokenTree>) -> Option<Raw> {
    let mut tokens = tokens.into_iter().peekable();
    let first = tokens.next()?;
    let span = first.span();
    let TokenTree::Ident(first) = first else {
        return Some(Raw {
            path: Vec::new(),
            value: None,
            span,
        });
    };
    let mut path = vec![first];
    loop {
        match tokens.peek() {
            Some(TokenTree::Punct(p)) if p.as_char() == ':' => {
                tokens.next();
                if !matches!(tokens.next(), Some(TokenTree::Punct(p)) if p.as_char() == ':') {
                    path.clear();
                    break;
                }
                if let Some(TokenTree::Ident(ident)) = tokens.next() {
                    path.push(ident);
                } else {
                    path.clear();
                    break;
                }
            }
            _ => break,
        }
    }
    let value = match tokens.next() {
        Some(TokenTree::Punct(p)) if p.as_char() == '=' => Some(tokens.collect()),
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => Some(g.stream()),
        _ => None,
    };
    Some(Raw { path, value, span })
}

/// Whether the entries say `untagged`.
pub(crate) fn is_untagged(entries: &[Entry]) -> bool {
    entries
        .iter()
        .any(|entry| entry.shape_key() == Some("untagged"))
}

/// The keys `era(..)` takes after its era.
const ERA_KEYS: &[&str] = &["wrong_type", "missing", "invalid", "molang"];

/// Reads `era(ERA, key = value, ..)`: the era's expression, then its keys.
fn era_decl(outer: &Entry) -> Result<EraDecl> {
    let span = outer.span;
    let usage = "`era` is `era(ERA, key = value, ..)`: a \
                 `schema::VersionRange`, then `wrong_type`, `missing`, `invalid` or `molang`";
    let Some(tokens) = outer.value.clone() else {
        return Err(Error::new(span, usage));
    };
    let mut parts: Vec<Vec<TokenTree>> = vec![Vec::new()];
    for token in tokens {
        if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
            parts.push(Vec::new());
        } else if let Some(part) = parts.last_mut() {
            part.push(token);
        }
    }
    let mut parts = parts.into_iter().filter(|part| !part.is_empty());
    let Some(era) = parts.next() else {
        return Err(Error::new(span, usage));
    };
    let era: Expr = syn::parse2(era.into_iter().collect())?;
    let mut out = EraDecl {
        era,
        wrong_type: None,
        missing: None,
        invalid: None,
        molang: None,
        span,
    };
    let mut any = false;
    for part in parts {
        let Some(inner) = raw(part) else {
            return Err(Error::new(span, usage));
        };
        let key = match inner.path.as_slice() {
            [key] => key.to_string(),
            _ => String::new(),
        };
        if !ERA_KEYS.contains(&key.as_str()) {
            return Err(Error::new(inner.span, usage));
        }
        let inner = Entry {
            key: key.clone(),
            kind: KeyKind::Unknown,
            value: inner.value,
            span: inner.span,
        };
        let Some(expr) = inner.expr() else {
            return Err(Error::new(
                inner.span,
                format!("`{key}` in `era` takes a value"),
            ));
        };
        let slot = match key.as_str() {
            "wrong_type" => &mut out.wrong_type,
            "missing" => &mut out.missing,
            "invalid" => &mut out.invalid,
            _ => &mut out.molang,
        };
        if slot.replace(expr?).is_some() {
            return Err(Error::new(
                inner.span,
                format!("duplicate `{key}` in `era`"),
            ));
        }
        any = true;
    }
    if !any {
        return Err(Error::new(span, usage));
    }
    Ok(out)
}

/// Records `value` in `slot`, or the duplicate's error.
fn once<T>(slot: &mut Option<T>, value: T, key: &str, span: Span, errors: &mut Vec<Error>) {
    if slot.is_some() {
        errors.push(Error::new(span, format!("duplicate `{key}`")));
    } else {
        *slot = Some(value);
    }
}

/// A stored key's string literal.
fn string_value(entry: &Entry, key: &str) -> Result<LitStr> {
    let Some(value) = &entry.value else {
        return Err(Error::new(
            entry.span,
            format!("`{key}` takes a string literal"),
        ));
    };
    syn::parse2::<LitStr>(value.clone()).map_err(|_| {
        Error::new_spanned(
            value,
            format!("`{key}` takes a string literal, as in `{key} = \"..\"`"),
        )
    })
}

/// A shape key's string literal (`rename = ".."`), or its error.
fn shape_string(entry: &Entry) -> Result<LitStr> {
    match entry.expr() {
        Some(Ok(Expr::Lit(syn::ExprLit {
            lit: Lit::Str(lit), ..
        }))) => Ok(lit),
        _ => Err(Error::new(
            entry.span,
            format!(
                "`{key}` takes a string literal, as in `{key} = \"..\"`",
                key = entry.key
            ),
        )),
    }
}

/// A shape key's `rename_all` rule, or its error.
fn rename_rule(entry: &Entry) -> Result<RenameRule> {
    let lit = shape_string(entry)?;
    RenameRule::parse(&lit.value()).ok_or_else(|| {
        Error::new(
            lit.span(),
            format!("unknown `rename_all` rule `{}`", lit.value()),
        )
    })
}

/// A shape key that is a flag: `true`, or the error of a value given to it.
fn shape_flag(entry: &Entry, errors: &mut Vec<Error>) -> bool {
    if entry.value.is_some() {
        errors.push(Error::new(
            entry.span,
            format!("`{}` takes no value", entry.key),
        ));
        return false;
    }
    true
}

/// A shape key's value as an expression (`skip_write_if = path`), or its error.
fn shape_expr(entry: &Entry) -> Result<Expr> {
    match entry.expr() {
        Some(expr) => expr,
        None => Err(Error::new(
            entry.span,
            format!(
                "`{key}` takes a value, as in `{key} = path`",
                key = entry.key
            ),
        )),
    }
}

/// A shape key's value as a type (`via = Type`), or its error.
fn shape_type(entry: &Entry) -> Result<syn::Type> {
    match &entry.value {
        Some(value) => syn::parse2(value.clone()),
        None => Err(Error::new(
            entry.span,
            format!(
                "`{key}` takes a type, as in `{key} = Type`",
                key = entry.key
            ),
        )),
    }
}

/// Records the shape key `entry`'s value in `slot`, or the error of its value or of a second
/// one.
fn shape_once<T>(slot: &mut Option<T>, value: Result<T>, entry: &Entry, errors: &mut Vec<Error>) {
    match value {
        Err(error) => errors.push(error),
        Ok(_) if slot.is_some() => {
            errors.push(Error::new(entry.span, format!("duplicate `{}`", entry.key)));
        }
        Ok(value) => *slot = Some(value),
    }
}

/// `unknown`'s word, checked.
fn unknown_word(entry: &Entry) -> Result<String> {
    let lit = string_value(entry, "unknown")?;
    let word = lit.value();
    if ["keep", "report", "reject", "ignore", "component", "silent"].contains(&word.as_str()) {
        Ok(word)
    } else {
        Err(Error::new(
            lit.span(),
            format!(
                "`{word}` is not an unknown-member rule: expected `keep`, `report`, `reject`, \
                 `ignore`, `component` or `silent`"
            ),
        ))
    }
}

/// A bound's value: a number literal, a negated one, or one identifier.
fn limit(entry: &Entry, op: Op) -> Result<LimitDecl> {
    let wrong = || {
        Error::new(
            entry.span,
            format!(
                "`{}` takes a number or the name of another field of the struct",
                op.key()
            ),
        )
    };
    let Some(Ok(expr)) = entry.expr() else {
        return Err(wrong());
    };
    match &expr {
        Expr::Lit(lit) if matches!(lit.lit, Lit::Int(_) | Lit::Float(_)) => {
            Ok(LimitDecl::Num(expr))
        }
        Expr::Unary(unary)
            if matches!(unary.op, syn::UnOp::Neg(_))
                && matches!(&*unary.expr, Expr::Lit(lit) if matches!(lit.lit, Lit::Int(_) | Lit::Float(_))) =>
        {
            Ok(LimitDecl::Num(expr))
        }
        Expr::Path(path) if path.qself.is_none() => match path.path.get_ident() {
            Some(ident) => Ok(LimitDecl::Field(ident.clone())),
            None => Err(Error::new_spanned(&expr, wrong().to_string())),
        },
        _ => Err(Error::new_spanned(&expr, wrong().to_string())),
    }
}

/// `multiple_of`'s step: a positive number literal.
fn step(entry: &Entry) -> Result<f64> {
    let wrong = |span: Span| {
        Error::new(
            span,
            "`multiple_of` takes a positive number literal, as in `multiple_of = 16`",
        )
    };
    let Some(Ok(expr)) = entry.expr() else {
        return Err(wrong(entry.span));
    };
    let step = match &expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(int), ..
        }) => int.base10_parse::<f64>().ok(),
        Expr::Lit(syn::ExprLit {
            lit: Lit::Float(float),
            ..
        }) => float.base10_parse::<f64>().ok(),
        _ => None,
    };
    match step {
        Some(step) if step.is_finite() && step > 0.0 => Ok(step),
        _ => Err(Error::new_spanned(&expr, wrong(entry.span).to_string())),
    }
}

/// A key whose value is one of two words: `true` for `yes`, `false` for `no`.
fn either_word(entry: &Entry, key: &str, yes: &str, no: &str) -> Result<bool> {
    let lit = string_value(entry, key)?;
    let word = lit.value();
    if word == yes || word == no {
        Ok(word == yes)
    } else {
        Err(Error::new(
            lit.span(),
            format!("`{key}` takes \"{yes}\" or \"{no}\""),
        ))
    }
}

/// `min_len`'s or `max_len`'s count: an integer literal.
fn length(entry: &Entry, key: &str) -> Result<usize> {
    let wrong = |span: Span| {
        Error::new(
            span,
            format!("`{key}` takes a whole number literal, as in `{key} = 1`"),
        )
    };
    let Some(Ok(expr)) = entry.expr() else {
        return Err(wrong(entry.span));
    };
    match &expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(int), ..
        }) => int.base10_parse::<usize>().map_err(|_| wrong(entry.span)),
        _ => Err(Error::new_spanned(&expr, wrong(entry.span).to_string())),
    }
}

/// `members`' names: an array of distinct string literals, at least one.
fn member_names(entry: &Entry) -> Result<Vec<String>> {
    let wrong = |span: Span| {
        Error::new(
            span,
            "`members` takes the names of the members, as in `members = [\"a\", \"b\"]`",
        )
    };
    let Some(value) = &entry.value else {
        return Err(wrong(entry.span));
    };
    let bracketed = match value.clone().into_iter().collect::<Vec<_>>().as_slice() {
        [TokenTree::Group(group)] if group.delimiter() == Delimiter::Bracket => group.stream(),
        _ => return Err(wrong(entry.span)),
    };
    let lits = syn::parse::Parser::parse2(
        syn::punctuated::Punctuated::<LitStr, syn::Token![,]>::parse_terminated,
        bracketed,
    )
    .map_err(|error| wrong(error.span()))?;
    let mut names: Vec<String> = Vec::new();
    for lit in lits {
        if names.contains(&lit.value()) {
            return Err(Error::new(
                lit.span(),
                format!("`{}` is named twice in `members`", lit.value()),
            ));
        }
        names.push(lit.value());
    }
    if names.is_empty() {
        return Err(wrong(entry.span));
    }
    Ok(names)
}

/// The names of `read_by = "a b"`, split at spaces: at least one, none twice.
fn read_by_names(lit: &LitStr) -> Result<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    for name in lit.value().split_whitespace() {
        if names.iter().any(|known| known == name) {
            return Err(Error::new(
                lit.span(),
                format!("`{name}` is named twice in `read_by`"),
            ));
        }
        names.push(name.to_owned());
    }
    if names.is_empty() {
        return Err(Error::new(
            lit.span(),
            "`read_by` names the parts that read the member, as in \
             `read_by = \"sprite text\"`: give at least one",
        ));
    }
    Ok(names)
}

/// A key's value as an expression; the error of a valued key written without one.
fn value_expr(entry: &Entry, key: &str) -> Result<Expr> {
    match entry.expr() {
        Some(expr) => expr,
        None => Err(Error::new(entry.span, format!("`{key}` requires a value"))),
    }
}

/// Records the bound `entry` states on `out`, or the error of a second one on a side.
fn push_bound(out: &mut FieldAttrs, entry: &Entry, op: Op) -> Result<()> {
    let span = entry.span;
    let limit = limit(entry, op)?;
    if let Some(previous) = out.bounds.iter().find(|b| b.op.same_side(op)) {
        let message = if previous.op == op {
            format!("duplicate `{}`", op.key())
        } else {
            format!(
                "`{}` and `{}` bound the same side: keep one",
                previous.op.key(),
                op.key()
            )
        };
        return Err(Error::new(span, message));
    }
    out.bounds.push(BoundDecl { op, limit, span });
    Ok(())
}

impl FieldAttrs {
    /// Reads a field's entries; each malformed key keeps its error and is left out.
    pub(crate) fn read(entries: Vec<Entry>) -> Self {
        let mut out = FieldAttrs::default();
        let mut errors = Vec::new();
        for entry in &entries {
            if let Some(key) = entry.shape_key() {
                out.read_shape(entry, key, &mut errors);
                continue;
            }
            let Some(key) = entry.addon_key() else {
                continue;
            };
            if let Err(error) = out.read_key(entry, key, &mut errors) {
                errors.push(error);
            }
        }
        out.entries = entries;
        out.errors = errors;
        out
    }

    /// Reads one add-on key; `errors` takes a duplicate's error, the result a malformed
    /// value's.
    fn read_key(&mut self, entry: &Entry, key: &str, errors: &mut Vec<Error>) -> Result<()> {
        let span = entry.span;
        if matches!(
            key,
            "since_format" | "since_engine" | "until_engine" | "unknown"
        ) {
            self.stored.get_or_insert(span);
        }
        match key {
            "since_format" | "since_engine" | "until_engine" => {
                let version = Version::parse(&string_value(entry, key)?)?;
                let slot = match key {
                    "since_format" => &mut self.since_format,
                    "since_engine" => &mut self.since_engine,
                    _ => &mut self.until_engine,
                };
                once(slot, version, key, span, errors);
            }
            "unknown" => {
                let word = unknown_word(entry)?;
                once(&mut self.unknown, word, key, span, errors);
            }
            "fallback" | "molang" | "molang_with" | "read_with" | "absent_with" | "read_beside"
            | "check_with" | "wrong_type" | "missing" | "invalid" | "low_code" | "high_code"
            | "negative" | "keys" | "guard" => {
                let expr = value_expr(entry, key)?;
                let slot = match key {
                    "fallback" => &mut self.fallback,
                    "molang" => &mut self.molang,
                    "molang_with" => &mut self.molang_with,
                    "wrong_type" => &mut self.wrong_type,
                    "missing" => &mut self.missing,
                    "invalid" => &mut self.invalid,
                    "negative" => &mut self.negative,
                    "low_code" => &mut self.low_code,
                    "high_code" => &mut self.high_code,
                    "check_with" => &mut self.check_with,
                    "keys" => &mut self.keys,
                    "absent_with" => &mut self.absent_with,
                    "guard" => &mut self.guard,
                    "read_beside" => &mut self.read_beside,
                    _ => &mut self.read_with,
                };
                once(slot, (expr, span), key, span, errors);
            }
            "min_len" | "max_len" => {
                let count = length(entry, key)?;
                let slot = if key == "min_len" {
                    &mut self.min_len
                } else {
                    &mut self.max_len
                };
                once(slot, (count, span), key, span, errors);
            }
            "multiple_of" => {
                let step = step(entry)?;
                once(&mut self.multiple_of, (step, span), key, span, errors);
            }
            "foreign_event" | "required" | "kept" | "finite" | "iterated" | "drop" | "ends"
            | "if_kind" | "reads_null" | "scope" | "reads_absent" => {
                let slot = match key {
                    "foreign_event" => &mut self.foreign_event,
                    "required" => &mut self.required,
                    "kept" => &mut self.kept,
                    "finite" => &mut self.finite,
                    "iterated" => &mut self.iterated,
                    "drop" => &mut self.drop,
                    "ends" => &mut self.ends,
                    "if_kind" => &mut self.if_kind,
                    "reads_null" => &mut self.reads_null,
                    "scope" => &mut self.scope,
                    _ => &mut self.reads_absent,
                };
                once(slot, span, key, span, errors);
            }
            "members" => {
                let names = member_names(entry)?;
                once(&mut self.members, (names, span), key, span, errors);
            }
            "era" => self.eras.push(era_decl(entry)?),
            "or_kept" => {
                let told = either_word(entry, key, "told", "silent")?;
                once(&mut self.or_kept, (told, span), key, span, errors);
            }
            "read_by" => {
                let names = read_by_names(&string_value(entry, key)?)?;
                once(&mut self.read_by, (names, span), key, span, errors);
            }
            "getter" => {
                let value = string_value(entry, key)?.value();
                once(&mut self.getter, (value, span), key, span, errors);
            }
            other => {
                if let Some(op) = Op::from_key(other) {
                    push_bound(self, entry, op)?;
                }
            }
        }
        Ok(())
    }

    /// Reads one key of the JSON shape: `default`, `rename`, `alias`, the skips, `omit_empty`,
    /// `flatten`, `via` and `write_with`; a container's key is the placement's to refuse.
    fn read_shape(&mut self, entry: &Entry, key: &str, errors: &mut Vec<Error>) {
        match key {
            "default" => {
                let value = entry.expr().transpose().map(|value| DefaultDecl {
                    value,
                    span: entry.span,
                });
                shape_once(&mut self.default, value, entry, errors);
            }
            "rename" => {
                let value = shape_string(entry).map(|lit| lit.value());
                shape_once(&mut self.rename, value, entry, errors);
            }
            "alias" => {
                let value = shape_string(entry).map(|lit| lit.value());
                shape_once(&mut self.alias, value, entry, errors);
            }
            "skip" => self.skip |= shape_flag(entry, errors),
            "skip_read" => self.skip_read |= shape_flag(entry, errors),
            "skip_write" => self.skip_write |= shape_flag(entry, errors),
            "omit_empty" => self.omit_empty |= shape_flag(entry, errors),
            "flatten" => self.flatten |= shape_flag(entry, errors),
            "skip_write_if" => {
                shape_once(&mut self.skip_write_if, shape_expr(entry), entry, errors);
            }
            "write_with" => shape_once(&mut self.write_with, shape_expr(entry), entry, errors),
            "via" => shape_once(&mut self.via, shape_type(entry), entry, errors),
            _ => {}
        }
    }
}

impl ContainerAttrs {
    /// Reads a struct's or enum's entries; a key the place has no use for is left to the
    /// placement rules.
    pub(crate) fn read(entries: Vec<Entry>, place: Place) -> Self {
        let mut out = ContainerAttrs::default();
        let mut errors = Vec::new();
        for entry in &entries {
            if let Some(key) = entry.shape_key() {
                out.read_shape(entry, key, &mut errors);
                continue;
            }
            let Some(key) = entry.addon_key() else {
                continue;
            };
            out.spans.push((key.to_owned(), entry.span));
            if let Err(error) = out.read_key(entry, key, place, &mut errors) {
                errors.push(error);
            }
        }
        out.entries = entries;
        out.errors = errors;
        out
    }

    /// Reads one key of the JSON shape of a container; a field's key is the placement's to
    /// refuse.
    fn read_shape(&mut self, entry: &Entry, key: &str, errors: &mut Vec<Error>) {
        match key {
            "rename_all" => shape_once(&mut self.rename_all, rename_rule(entry), entry, errors),
            "transparent" => self.transparent |= shape_flag(entry, errors),
            "untagged" => self.untagged |= shape_flag(entry, errors),
            "deny_unknown_fields" => self.deny_unknown_fields |= shape_flag(entry, errors),
            "tag" => {
                let value = shape_string(entry).map(|lit| lit.value());
                shape_once(&mut self.tag, value, entry, errors);
            }
            "content" => {
                let value = shape_string(entry).map(|lit| (lit.value(), entry.span));
                shape_once(&mut self.content, value, entry, errors);
            }
            "via" => shape_once(&mut self.via, shape_type(entry), entry, errors),
            "write_with" => shape_once(&mut self.write_with, shape_expr(entry), entry, errors),
            "default" if shape_flag(entry, errors) => {
                self.default.get_or_insert(entry.span);
            }
            _ => {}
        }
    }

    /// Reads one add-on key of a container, where `place` has a use for it.
    fn read_key(
        &mut self,
        entry: &Entry,
        key: &str,
        place: Place,
        errors: &mut Vec<Error>,
    ) -> Result<()> {
        let span = entry.span;
        let is_struct = place == Place::Struct;
        let tagged = matches!(place, Place::Untagged | Place::Tagged);
        let slot = match key {
            "unknown" => {
                let word = unknown_word(entry)?;
                once(&mut self.unknown, word, key, span, errors);
                return Ok(());
            }
            "quiet" if is_struct => {
                self.quiet = string_value(entry, key)?
                    .value()
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect();
                return Ok(());
            }
            "trigger" if is_struct => {
                self.trigger = true;
                return Ok(());
            }
            "string_only" if place == Place::Enum => {
                self.string_only = true;
                return Ok(());
            }
            "order" if place == Place::Enum => {
                let lit = string_value(entry, key)?;
                if lit.value() != "game" {
                    return Err(Error::new(
                        lit.span(),
                        "`order` takes \"game\": the enum states its own `ALL` in the \
                         game's order",
                    ));
                }
                self.order_game = true;
                return Ok(());
            }
            "rule" if is_struct => &mut self.rule,
            "after_read" if is_struct || place == Place::Tagged => &mut self.after_read,
            "after_members" if is_struct => &mut self.after_members,
            "unknown_with" if is_struct => &mut self.unknown_with,
            "molang_with" if is_struct => &mut self.molang_with,
            "molang" if is_struct => &mut self.molang,
            "invalid" if tagged => &mut self.invalid,
            "wrong_type" if is_struct => &mut self.wrong_type,
            "arity" if is_struct => &mut self.arity,
            "guard" if is_struct => &mut self.guard,
            "tag_with" if place == Place::Tagged => &mut self.tag_with,
            _ => return Ok(()),
        };
        let expr = value_expr(entry, key)?;
        once(slot, (expr, span), key, span, errors);
        Ok(())
    }
}

impl VariantAttrs {
    /// Reads a variant's entries at `place`: its `rename` and `rename_all`, and of a variant of
    /// an enum with data the checked `unknown` (a struct variant's alone, `named`) and, for a
    /// tagged enum, its checked engines.
    pub(crate) fn read(entries: Vec<Entry>, place: Place, named: bool) -> Self {
        let mut out = VariantAttrs::default();
        for entry in &entries {
            match (entry.shape_key(), entry.addon_key()) {
                (Some("rename"), _) => {
                    let value = shape_string(entry).map(|lit| lit.value());
                    shape_once(&mut out.rename, value, entry, &mut out.errors);
                }
                (Some("rename_all"), _) => {
                    shape_once(
                        &mut out.rename_all,
                        rename_rule(entry),
                        entry,
                        &mut out.errors,
                    );
                }
                (_, Some("unknown")) if place == Place::Variant => {}
                (_, Some("unknown")) if !named => out.errors.push(Error::new(
                    entry.span,
                    "`unknown` is about the members of an object: put it on a struct \
                     variant, whose members it is about",
                )),
                (_, Some("unknown")) => match unknown_word(entry) {
                    Ok(word) => out.unknown = Some(word),
                    Err(error) => out.errors.push(error),
                },
                (_, Some(key @ ("since_engine" | "until_engine")))
                    if place == Place::TaggedVariant =>
                {
                    match string_value(entry, key).and_then(|lit| Version::parse(&lit)) {
                        Ok(version) if key == "since_engine" => out.since_engine = Some(version),
                        Ok(version) => out.until_engine = Some(version),
                        Err(error) => out.errors.push(error),
                    }
                }
                _ => {}
            }
        }
        out.entries = entries;
        out
    }
}

/// The tokens of `value` as one line, for a message.
pub(crate) fn text(value: &impl ToTokens) -> String {
    value.to_token_stream().to_string()
}
