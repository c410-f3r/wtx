// FIXME(STABLE): macro_metavar_expr

#![allow(clippy::unused_unit, reason = "macro-generated code")]

macro_rules! impl_tuples {
  ($( [$($T:ident($IDX:tt))*] )+) => {
    #[cfg(feature = "database")]
    mod database {
      use crate::database::{Database, FromRecords, FromRecordsParams, Record, Records, RecordValues, Typed, record_values::encode};
      use crate::codec::{Decode, Encode};

      $(
        impl<'exec, DB, $($T,)*> FromRecords<'exec, DB> for ($( $T, )*)
        where
          DB: Database,
          $($T: Decode<'exec, DB>,)*
          i32: Decode<'exec, DB>
        {
          const FIELDS_BASE: &'static str = "";
          const FIELDS_NUM: u16 = const { 0 $(+ { const $T: u16 = 1; $T })* };
          const ID_IDX: Option<usize> = None;

          // Placeholder. Does not have any actual use.
          type IdTy = i32;

          #[inline]
          fn from_records(
            _: &mut FromRecordsParams<DB::Record<'exec>>,
            records: &DB::Records<'exec>,
          ) -> Result<Self, DB::Error> {
            let mut _idx: usize = 0;
            let _record = crate::misc::into_rslt(records.get(0))?;
            Ok(($( _record.decode::<_, $T>($IDX)?, )*))
          }
        }

        impl<DB, $($T,)*> RecordValues<DB> for ($( $T, )*)
        where
          DB: Database,
          $($T: Encode<DB> + Typed<DB>,)*
        {
          #[inline]
          fn encode_values<'bytes, 'rem, AUX>(
            &self,
            _aux: &mut AUX,
            _ew: &mut DB::EncodeWrapper<'bytes, 'bytes, 'rem>,
            mut _prefix_cb: impl FnMut(&mut AUX, &mut DB::EncodeWrapper<'bytes, 'bytes, 'rem>) -> usize,
            mut _suffix_cb: impl FnMut(&mut AUX, &mut DB::EncodeWrapper<'bytes, 'bytes, 'rem>, bool, usize) -> usize,
          ) -> Result<usize, DB::Error> {
            let mut _n: usize = 0;
            $(
              encode(
                _aux,
                &self.$IDX,
                _ew,
                &mut _n,
                &mut _prefix_cb,
                &mut _suffix_cb
              )?;
            )*
            Ok(_n)
          }

          #[inline]
          fn len(&self) -> usize {
            const { 0 $(+ { const $T: usize = 1; $T })* }
          }

          #[allow(unused_mut, reason = "0-arity tuple")]
          #[inline]
          fn walk(&self, mut _cb: impl FnMut(bool, Option<DB::Ty>) -> Result<(), DB::Error>) -> Result<(), DB::Error> {
            $( _cb(self.$IDX.is_null(), self.$IDX.runtime_ty())?; )*
            Ok(())
          }
        }
      )+
    }

    #[cfg(feature = "http2-server-framework")]
    mod http_server_framework {
      use crate::{
        collections::{ArrayVectorCopy, VectorU16, ShortStrU8},
        http::{
          OperationMode, HttpError, Method, StatusCode, AutoStream, ManualStream, Request,
          MsgBufferString, Response,
          http2_server_framework::{
            Endpoint, Middleware, PathParams, HttpRouterNode, EndpointNode,
          }
        },
      };
      use core::ops::ControlFlow;

      $(
        impl<$($T,)* DATA, ERR> Middleware<DATA, ERR> for ($($T,)*)
        where
          $($T: Middleware<DATA, ERR>,)*
          ERR: From<crate::Error>
        {
          type Aux = ($($T::Aux,)*);

          #[inline]
          fn aux(&self) -> Self::Aux {
            ($(self.$IDX.aux(),)*)
          }

          #[inline]
          async fn req(
            &self,
            _data: &mut DATA,
            _mw_aux: &mut Self::Aux,
            _req: &mut Request<MsgBufferString>,
          ) -> Result<ControlFlow<StatusCode, ()>, ERR> {
            $({
              let control_flow = self.$IDX.req(_data, &mut _mw_aux.$IDX, _req).await?;
              if let ControlFlow::Break(status_code) = control_flow {
                return Ok(ControlFlow::Break(status_code));
              }
            })*
            Ok(ControlFlow::Continue(()))
          }

          #[inline]
          async fn res(
            &self,
            _data: &mut DATA,
            _mw_aux: &mut Self::Aux,
            _res: Response<&mut MsgBufferString>,
          ) -> Result<ControlFlow<StatusCode, ()>, ERR> {
            $({
              let local_res = Response {
                msg_data: &mut *_res.msg_data,
                status_code: _res.status_code,
              };
              let control_flow = self.$IDX.res(_data, &mut _mw_aux.$IDX, local_res).await?;
              if let ControlFlow::Break(status_code) = control_flow {
                return Ok(ControlFlow::Break(status_code));
              }
            })*
            Ok(ControlFlow::Continue(()))
          }
        }

        impl<$($T,)* DATA, ERR, STREAM> Endpoint<DATA, ERR, STREAM> for ($(PathParams<$T>,)*)
        where
          $($T: Endpoint<DATA, ERR, STREAM>,)*
          ERR: From<crate::Error>,
        {
          const OM: OperationMode = OperationMode::Auto;

          #[inline]
          async fn auto(
            &self,
            _auto_stream: &mut AutoStream<DATA>,
            _path_leafs: (u8, &[HttpRouterNode]),
          ) -> Result<StatusCode, ERR> {
            match _path_leafs.1.get(usize::from(_path_leafs.0)) {
              Some(el) => match el.idx {
                $(
                  $IDX => {
                    return self
                      .$IDX
                      .value
                      .auto(_auto_stream, (_path_leafs.0.wrapping_add(1), _path_leafs.1))
                      .await;
                  }
                )*
                _ => Err(ERR::from(HttpError::UriMismatch.into()))
              },
              None => Ok(StatusCode::MethodNotAllowed)
            }
          }

          #[inline]
          async fn manual(
            &self,
            _manual_stream: ManualStream<DATA, STREAM>,
            _path_leafs: (u8, &[HttpRouterNode]),
          ) -> Result<(), ERR> {
            match _path_leafs.1.get(usize::from(_path_leafs.0)).map(|el| el.idx) {
              $(
                Some($IDX) => {
                  return self
                    .$IDX
                    .value
                    .manual(_manual_stream, (_path_leafs.0.wrapping_add(1), _path_leafs.1))
                    .await;
                }
              )*
              _ => Err(ERR::from(HttpError::UriMismatch.into()))
            }
          }
        }

        impl<$($T,)* DATA, ERR, STREAM> EndpointNode<DATA, ERR, STREAM> for ($(PathParams<$T>,)*)
        where
          $($T: EndpointNode<DATA, ERR, STREAM>,)*
          ERR: From<crate::Error>,
        {
          const IS_ROUTER: bool = false;

          #[inline]
          fn method(&self) -> Option<Method> {
            None
          }

          #[inline]
          fn paths_indices(
            &self,
            _vec: &mut VectorU16<ArrayVectorCopy<HttpRouterNode, 4>>,
            _prev: ArrayVectorCopy<HttpRouterNode, 4>
          ) -> crate::Result<()> {
            $({
              let mut local_prev = _prev.clone();
              local_prev.push(HttpRouterNode::new(
                $IDX,
                $T::method(&self.$IDX.value),
                $T::OM,
                ShortStrU8::new(self.$IDX.full_path)?,
              ))?;
              if $T::IS_ROUTER {
                self.$IDX.value.paths_indices(_vec, local_prev)?;
              } else {
                _vec.push(local_prev)?;
              }
            })*
            Ok(())
          }
        }
      )+
    }

    mod lease {
      use crate::misc::{Lease, LeaseMut};

      $(
        impl<$($T,)*> Lease<Self> for ($( $T, )*) {
          #[inline]
          fn lease(&self) -> &Self {
            self
          }
        }

        impl<$($T,)*> LeaseMut<Self> for ($( $T, )*) {
          #[inline]
          fn lease_mut(&mut self) -> &mut Self {
            self
          }
        }
      )+
    }

    #[cfg(feature = "postgres")]
    mod postgres {
      use crate::{
        codec::{Decode, Encode},
        database::{
          Typed, client::postgres::{PostgresDecodeWrapper, PostgresEncodeWrapper, Postgres, StructDecoder, StructEncoder},
        },
      };

      $(
        impl<'de, $($T,)* ERR> Decode<'de, Postgres<ERR>> for ($( $T, )*)
        where
          $($T: Decode<'de, Postgres<ERR>>,)*
          ERR: From<crate::Error>,
        {
          #[inline]
          fn decode(dw: &mut PostgresDecodeWrapper<'de, '_>) -> Result<Self, ERR> {
            let mut _sd = StructDecoder::<ERR>::new(dw);
            Ok((
              $( _sd.decode::<$T>()?, )*
            ))
          }
        }

        impl<$($T,)* ERR> Encode<Postgres<ERR>> for ($( $T, )*)
        where
          $($T: Encode<Postgres<ERR>> + Typed<Postgres<ERR>>,)*
          ERR: From<crate::Error>,
        {
          #[inline]
          fn encode(&self, _ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), ERR> {
            let mut _ev = StructEncoder::<ERR>::new(_ew)?;
            $(
              _ev = _ev.encode(&self.$IDX)?;
            )*
            Ok(())
          }
        }
      )+
    }

    #[cfg(feature = "web-socket-server-framework")]
    mod web_socket_server_framework {
      use alloc::string::String;
      use crate::{
        collections::VectorUsize,
        executor::Executor,
        http::{Router, WebSocketRouter},
        futures::FnFut,
        web_socket::{WebSocket, WebSocketCompressionParams},
      };

      type LocalWs<T2, EX, TCX> = WebSocket<
        <T2 as WebSocketCompressionParams<false>>::NegotiatedCompressionParams,
        <EX as Executor>::TcpStream,
        TCX,
        false,
      >;

      $(
        impl<$($T,)* CO, ER, EX, TCX> WebSocketRouter<CO, ER, EX, TCX> for (
          $(
            (&'static str, $T),
          )*
        )
        where
          $($T: FnFut<(VectorUsize<u8>, LocalWs<CO, EX, TCX>), Result = Result<(), ER>>,)*
          CO: WebSocketCompressionParams<false>,
          ER: From<crate::Error>,
          EX: Executor,
        {
          #[inline]
          async fn call(
            &self,
            matcher: &Router<u8>,
            path: String,
            _ws: LocalWs<CO, EX, TCX>,
          ) -> Result<(), ER> {
            let rslt = matcher.find(&path)?;
            match rslt.data() {
              $(
                $IDX => (self.$IDX.1).call((path.into_bytes().try_into()?, _ws)).await?,
              )*
              _ => {}
            }
            Ok(())
          }

          #[inline]
          fn paths(&self) -> impl ExactSizeIterator<Item = &'static str> {
            [$(self.$IDX.0,)*].into_iter()
          }
        }
      )+
    }
  }
}

mod _16_tuple_impls {
  impl_tuples! {
    []
    [T0(0)]
    [T0(0) T1(1)]
    [T0(0) T1(1) T2(2)]
    [T0(0) T1(1) T2(2) T3(3)]
    [T0(0) T1(1) T2(2) T3(3) T4(4)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15)]
  }
}

#[cfg(feature = "32-tuple-impls")]
mod _32_tuple_impls {
  impl_tuples! {
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25) T26(26)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25) T26(26) T27(27)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25) T26(26) T27(27) T28(28)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25) T26(26) T27(27) T28(28) T29(29)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25) T26(26) T27(27) T28(28) T29(29) T30(30)]
    [T0(0) T1(1) T2(2) T3(3) T4(4) T5(5) T6(6) T7(7) T8(8) T9(9) T10(10) T11(11) T12(12) T13(13) T14(14) T15(15) T16(16) T17(17) T18(18) T19(19) T20(20) T21(21) T22(22) T23(23) T24(24) T25(25) T26(26) T27(27) T28(28) T29(29) T30(30) T31(31)]
  }
}
