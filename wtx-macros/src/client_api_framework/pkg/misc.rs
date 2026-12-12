use proc_macro2::{Ident, Span};
use quote::ToTokens as _;
use syn::{
  AngleBracketedGenericArguments, Attribute, GenericArgument, GenericParam, PathArguments,
  PathSegment, Token, Type, TypePath, TypeTuple, parse::Parse, punctuated::Punctuated,
  spanned::Spanned as _, token::Paren,
};

pub(crate) const EMPTY_GEN_ARGS: &Punctuated<GenericArgument, Token![,]> = &Punctuated::new();
pub(crate) const EMPTY_GEN_PARAMS: &Punctuated<GenericParam, Token![,]> = &Punctuated::new();
pub(crate) const EMPTY_PATH_SEGS: &Punctuated<PathSegment, Token![::]> = &Punctuated::new();

pub(crate) fn fresdiv_non_lf_params(
  fresdiv_params: &Punctuated<GenericParam, syn::token::Comma>,
) -> impl Iterator<Item = &GenericParam> {
  fresdiv_params.iter().filter(|param| !matches!(param, GenericParam::Lifetime(_)))
}

pub(crate) fn fresdiv_non_lf_params_without_bounds(
  fresdiv_params: &Punctuated<GenericParam, syn::token::Comma>,
) -> impl Iterator<Item = &Ident> {
  fresdiv_params.iter().filter_map(|param| match param {
    GenericParam::Const(elem) => Some(&elem.ident),
    GenericParam::Lifetime(_) => None,
    GenericParam::Type(elem) => Some(&elem.ident),
  })
}

pub(crate) fn from_camel_case_to_snake_case(string: &str) -> String {
  let mut snake_case_string = String::new();
  let mut iter = string.as_bytes().windows(2);
  if let Some(&[lhs, rhs]) = iter.next() {
    match (lhs.is_ascii_uppercase(), rhs.is_ascii_uppercase()) {
      (true, true) => {
        snake_case_string.push(lhs.to_ascii_lowercase().into());
        snake_case_string.push(rhs.to_ascii_lowercase().into());
      }
      (true, false) => {
        snake_case_string.push(lhs.to_ascii_lowercase().into());
        snake_case_string.push(rhs.into());
      }
      (false, true) => {
        snake_case_string.push(lhs.into());
        snake_case_string.push('_');
        snake_case_string.push(rhs.to_ascii_lowercase().into());
      }
      (false, false) => {
        snake_case_string.push(lhs.into());
        snake_case_string.push(rhs.into());
      }
    }
  }
  while let Some(&[lhs, rhs]) = iter.next() {
    match (lhs.is_ascii_uppercase(), rhs.is_ascii_uppercase()) {
      (true, true) => {
        snake_case_string.push(rhs.to_ascii_lowercase().into());
      }
      (false, true) => {
        snake_case_string.push('_');
        snake_case_string.push(rhs.to_ascii_lowercase().into());
      }
      (true | false, false) => {
        snake_case_string.push(rhs.into());
      }
    }
  }
  snake_case_string
}

pub(crate) fn inner_angle_bracketed_values(
  ty: &Type,
) -> Option<(&TypePath, &PathSegment, &AngleBracketedGenericArguments)> {
  let Type::Path(type_path) = ty else {
    return None;
  };
  let last_segment_path = type_path.path.segments.last()?;
  if let PathArguments::AngleBracketed(elem) = &last_segment_path.arguments {
    Some((type_path, last_segment_path, elem))
  } else {
    None
  }
}

pub(crate) fn is_empty_body_type(ty: &Type) -> bool {
  let Type::Path(type_path) = ty else {
    return false;
  };
  let Some(last_segment) = type_path.path.segments.last() else {
    return false;
  };
  last_segment.ident == "EmptyBody" && last_segment.arguments.is_none()
}

pub(crate) fn is_unit_type(ty_tuple: &TypeTuple) -> bool {
  ty_tuple.elems.is_empty()
}

pub(crate) const fn manage_unique_attribute<T>(opt: Option<&T>, span: Span) -> crate::Result<()> {
  if opt.is_some() { Err(crate::Error::DuplicatedGlobalPkgAttr(span)) } else { Ok(()) }
}

pub(crate) fn split_params(
  params: &Punctuated<GenericParam, Token![,]>,
) -> (impl Iterator<Item = &GenericParam>, impl Iterator<Item = &GenericParam>) {
  let idx = params
    .iter()
    .position(|elem| matches!(*elem, GenericParam::Type(_)))
    .unwrap_or_else(|| params.len());
  (params.iter().take(idx), params.iter().skip(idx))
}

pub(crate) fn take_unique_pkg_attr<A>(attrs: &mut Vec<Attribute>) -> crate::Result<Option<A>>
where
  A: Parse,
{
  let mut iter = attrs.iter().enumerate().filter_map(|(idx, attr)| {
    attr.path().segments.first().is_some_and(|segment| segment.ident == "pkg").then_some(idx)
  });
  let Some(idx) = iter.next() else { return Ok(None) };
  let has_more_than_one = iter.next().is_some();
  let attr = attrs.remove(idx);
  if has_more_than_one {
    return Err(crate::Error::DuplicatedLocalPkgAttr(attr.span()));
  }
  Ok(Some(syn::parse2(attr.into_token_stream())?))
}

pub(crate) fn unit_type() -> Type {
  Type::Tuple(TypeTuple {
    attrs: Vec::new(),
    paren_token: Paren(Span::mixed_site()),
    elems: Punctuated::new(),
  })
}
