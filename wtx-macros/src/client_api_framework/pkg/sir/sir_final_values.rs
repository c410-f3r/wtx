use crate::client_api_framework::{
  pkg::{
    data_format_elems::DataFormatElems,
    fir::{
      fir_after_sending_item_values::FirAfterSendingItemValues,
      fir_aux_item_values::FirAuxItemValues,
      fir_before_sending_item_values::FirBeforeSendingItemValues,
      fir_params_items_values::FirParamsItemValues, fir_req_item_values::FirReqItemValues,
      fir_res_item_values::FirRespItemValues,
    },
    misc::{fresdiv_non_lf_params, fresdiv_non_lf_params_without_bounds, split_params},
    sir::{sir_aux_item_values::SirAuxItemValues, sir_pkg_attr::SirPkaAttr},
  },
  transport_group::TransportGroup,
};
use proc_macro2::{Ident, Span, TokenStream};
use syn::{GenericParam, punctuated::Punctuated};

pub(crate) struct SirFinalValues {
  pub(crate) auxs: Vec<TokenStream>,
  pub(crate) package: TokenStream,
  pub(crate) package_impls: Vec<TokenStream>,
}

impl SirFinalValues {
  fn pkg_params<'any>(
    freqdiv: &'any FirReqItemValues<'any>,
    fparamsiv: &'any FirParamsItemValues<'any>,
    frespdiv: &'any FirRespItemValues<'any>,
  ) -> (impl Iterator<Item = &'any GenericParam>, impl Iterator<Item = &'any GenericParam>) {
    let (a_lts, a_tys) = split_params(fparamsiv.fpiv_params);
    let (b_lts, b_tys) = split_params(freqdiv.freqdiv_params);
    let (_c_lts, c_tys) = split_params(frespdiv.fresdiv_params);
    (a_lts.chain(b_lts), a_tys.chain(b_tys).chain(c_tys))
  }

  fn transport_params(transport_group: &TransportGroup) -> TokenStream {
    match transport_group {
      TransportGroup::Custom(tt) => tt.clone(),
      TransportGroup::Http => quote::quote!(wtx::client_api_framework::network::HttpParams),
      TransportGroup::Stub => quote::quote!(()),
      TransportGroup::WebSocket => quote::quote!(wtx::client_api_framework::network::WsParams),
    }
  }
}

impl<'module, 'others>
  TryFrom<(
    &'others mut String,
    FirParamsItemValues<'module>,
    FirReqItemValues<'module>,
    FirRespItemValues<'others>,
    SirPkaAttr,
    Option<FirAfterSendingItemValues<'module>>,
    Option<FirAuxItemValues<'module>>,
    Option<FirBeforeSendingItemValues<'module>>,
  )> for SirFinalValues
{
  type Error = crate::Error;

  #[inline]
  fn try_from(
    (camel_case_id, fparamsiv, freqdiv, frespdiv, spa, fasiv_opt, fauxiv_opt, fbefsiv_opt): (
      &'others mut String,
      FirParamsItemValues<'module>,
      FirReqItemValues<'module>,
      FirRespItemValues<'others>,
      SirPkaAttr,
      Option<FirAfterSendingItemValues<'module>>,
      Option<FirAuxItemValues<'module>>,
      Option<FirBeforeSendingItemValues<'module>>,
    ),
  ) -> Result<Self, Self::Error> {
    let FirParamsItemValues {
      fpiv_ident,
      fpiv_params,
      fpiv_where_predicates,
      fpiv_fields_attrs: _,
      fpiv_item: _,
      fpiv_ty: _,
    } = &fparamsiv;
    let FirReqItemValues {
      freqdiv_ident,
      freqdiv_params,
      freqdiv_where_predicates,
      freqdiv_fields_attrs: _,
      freqdiv_item: _,
      freqdiv_ty: _,
    } = &freqdiv;
    let FirRespItemValues {
      fresdiv_ident,
      fresdiv_params,
      fresdiv_where_predicates,
      fresdiv_fields_attrs: _,
      fresdiv_item: _,
      fresdiv_ty: _,
    } = &frespdiv;
    let SirPkaAttr { data_formats, id, transport_groups } = &spa;

    let camel_case_pkg_ident = &{
      let idx = camel_case_id.len();
      camel_case_id.push_str("Pkg");
      let ident = Ident::new(camel_case_id, Span::mixed_site());
      camel_case_id.truncate(idx);
      ident
    };

    let fasiv_fn_call_idents = fasiv_opt.as_ref().map(|el| &el.fasiv_fn_call_idents);
    let faftsiv_fn_where_predicates = fasiv_opt.as_ref().map(|el| &el.fasiv_where_predicates);

    let fbefsiv_fn_call_idents = fbefsiv_opt.as_ref().map(|el| &el.fbsiv_fn_call_idents);
    let fbefsiv_fn_where_predicates = fbefsiv_opt.as_ref().map(|el| &el.fbsiv_where_predicates);

    let saiv_tts = fauxiv_opt
      .as_ref()
      .map(|elem| {
        SirAuxItemValues::try_from((
          camel_case_id,
          camel_case_pkg_ident,
          elem,
          &fparamsiv,
          &freqdiv,
          &frespdiv,
          &spa,
        ))
      })
      .transpose()?
      .map_or_default(|elem| elem.saiv_tts);
    let mut package_impls = Vec::new();

    for data_format in data_formats {
      let DataFormatElems {
        dfe_ext_req_ctnt_wrapper,
        dfe_ext_res_ctnt_wrapper,
        dfe_data_format_builder_fn: _,
        dfe_pkgs_aux_call: _,
      } = data_format.elems();
      let iter = transport_groups
        .iter()
        .map(|el| (false, el))
        .chain(transport_groups.iter().map(|el| (true, el)));
      for (is_mut, transport_group) in iter {
        let res_lf_iter0 = fresdiv_associated_params(fresdiv_params);
        let res_lf_iter1 = fresdiv_associated_params(fresdiv_params);
        let before_sending_defaults = data_format.before_sending_defaults(transport_group);
        let fasiv_fn_name_ident_iter =
          fasiv_opt.as_ref().map(|el| &el.fasiv_item.sig.ident).into_iter();
        let fbsiv_fn_name_ident_iter =
          fbefsiv_opt.as_ref().map(|el| &el.fbsiv_item.sig.ident).into_iter();
        let fpiv_params_iter0 = fpiv_params.iter();
        let fpiv_params_iter1 = fpiv_params.iter();
        let fresdiv_params_iter0_without_bounds =
          fresdiv_non_lf_params_without_bounds(fresdiv_params);
        let fpiv_where_predicates_iter = fpiv_where_predicates.iter();
        let freqdiv_where_predicates_iter = freqdiv_where_predicates.iter();
        let fresdiv_where_predicates_iter0 = fresdiv_where_predicates.iter();
        let (lts, tys) = Self::pkg_params(&freqdiv, &fparamsiv, &frespdiv);
        let is_mut_lf = is_mut.then(|| quote::quote!('__is_mut)).into_iter();
        let tp = {
          let tt = Self::transport_params(transport_group);
          if is_mut { quote::quote!(&'__is_mut mut #tt) } else { tt }
        };
        package_impls.push(quote::quote!(
          impl<
            #(#is_mut_lf,)* #(#lts,)* #(#tys,)* __API, __APIPARAMS, __DRSR, __TRANSPORT
          > wtx::client_api_framework::pkg::Package<
            __API, __DRSR, __TRANSPORT, #tp
          > for #camel_case_pkg_ident<
            #(#fpiv_params_iter0,)*
            #(#fresdiv_params_iter0_without_bounds,)*
            wtx::codec::protocol::#dfe_ext_req_ctnt_wrapper<#freqdiv_ident<#freqdiv_params>>
          >
          where
            #faftsiv_fn_where_predicates
            #fbefsiv_fn_where_predicates
            #(#fpiv_where_predicates_iter,)*
            #(#freqdiv_where_predicates_iter,)*
            #(#fresdiv_where_predicates_iter0,)*
            for<'__drsr> wtx::codec::protocol::#dfe_ext_req_ctnt_wrapper<
              #freqdiv_ident<#freqdiv_params>
            >: wtx::codec::Encode<wtx::codec::GenericCodec<&'__drsr mut __DRSR, &'__drsr mut __DRSR>>,
            for<'__de, '__drsr> wtx::codec::protocol::#dfe_ext_res_ctnt_wrapper<
              #fresdiv_ident<#(#res_lf_iter0,)*>
            >: wtx::codec::DecodeSeq<'__de, wtx::codec::GenericCodec<&'__drsr mut __DRSR, &'__drsr mut __DRSR>>,
            __API: wtx::client_api_framework::Api<
                Error = <<#id as wtx::client_api_framework::ApiId>::Api<__APIPARAMS> as wtx::client_api_framework::Api>::Error,
                Id = #id
              >
              + wtx::misc::LeaseMut<<#id as wtx::client_api_framework::ApiId>::Api<__APIPARAMS>>
              + wtx::collections::SingleTypeStorage<Item = __APIPARAMS>
          {
            type ExternalRequestContent = wtx::codec::protocol::#dfe_ext_req_ctnt_wrapper<
              #freqdiv_ident<#freqdiv_params>
            >;
            type ExternalResponseContent<'__de> = wtx::codec::protocol::#dfe_ext_res_ctnt_wrapper<
              #fresdiv_ident<#(#res_lf_iter1,)*>
            >;
            type PackageParams = #fpiv_ident< #(#fpiv_params_iter1,)* >;

            #[inline]
            async fn after_sending(
              &mut self,
              (_api, _bytes, _drsr): (&mut __API, &mut wtx::collections::VectorUsize<u8>, &mut __DRSR),
              (_trans, _trans_params): (&mut __TRANSPORT, &mut #tp),
            ) -> Result<(), __API::Error> {
              #( #fasiv_fn_name_ident_iter(#fasiv_fn_call_idents).await?; )*
              Ok(())
            }

            #[inline]
            async fn before_sending(
              &mut self,
              (_api, _bytes, _drsr): (&mut __API, &mut wtx::collections::VectorUsize<u8>, &mut __DRSR),
              (_trans, _trans_params): (&mut __TRANSPORT, &mut #tp),
            ) -> Result<(), __API::Error> {
              #before_sending_defaults
              #( #fbsiv_fn_name_ident_iter(#fbefsiv_fn_call_idents).await?; )*
              Ok(())
            }

            #[inline]
            fn ext_req_content(&self) -> &Self::ExternalRequestContent {
              &self.content
            }

            #[inline]
            fn ext_req_content_mut(&mut self) -> &mut Self::ExternalRequestContent {
              &mut self.content
            }

            #[inline]
            fn pkg_params(&self) -> &Self::PackageParams {
              &self.params
            }

            #[inline]
            fn pkg_params_mut(&mut self) -> &mut Self::PackageParams {
              &mut self.params
            }
          }
        ));
      }
    }

    let fpiv_params_iter0 = fpiv_params.iter();
    let fpiv_params_iter1 = fpiv_params.iter();
    let fpiv_where_predicates_iter1 = fpiv_where_predicates.iter();
    let fresdiv_params_iter1 = fresdiv_non_lf_params(fresdiv_params);
    let fresdiv_where_predicates_iter1 = fresdiv_where_predicates.iter();
    let fresdiv_phantom_tys = fresdiv_params.iter().filter_map(|param| match param {
      GenericParam::Const(_) | GenericParam::Lifetime(_) => None,
      GenericParam::Type(elem) => {
        let ident = &elem.ident;
        Some(quote::quote!(fn() -> #ident))
      }
    });

    Ok(Self {
      auxs: saiv_tts,
      package: quote::quote!(
        /// Package containing all the expected parameters and data necessary to manage and issue
        /// a request.
        ///
        /// For more information, please see the official API's documentation.
        #[derive(Debug)]
        pub struct #camel_case_pkg_ident<#(#fpiv_params_iter0,)* #(#fresdiv_params_iter1,)* C>
        where
          #(#fpiv_where_predicates_iter1,)*
          #(#fresdiv_where_predicates_iter1,)*
        {
          /// Content. Data format containing request data.
          pub content: C,
          /// Parameters. Used across the package lifetime.
          pub params: #fpiv_ident<#(#fpiv_params_iter1,)*>,
          /// Response lifetimes, generics, etc...
          pub res: core::marker::PhantomData<(#(#fresdiv_phantom_tys,)*)>,
        }
      ),
      package_impls,
    })
  }
}

fn fresdiv_associated_params(
  fresdiv_params: &Punctuated<GenericParam, syn::token::Comma>,
) -> impl Iterator<Item = TokenStream> {
  fresdiv_params.iter().map(move |param| match param {
    GenericParam::Lifetime(_) => quote::quote!('__de),
    GenericParam::Type(elem) => {
      let ident = &elem.ident;
      quote::quote!(#ident)
    }
    GenericParam::Const(elem) => {
      let ident = &elem.ident;
      quote::quote!(#ident)
    }
  })
}
