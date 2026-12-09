macro_rules! final_generic_calls {
  ($cb:ident, $hdpm:ident, $scrp:ident) => {{
    change_final_stream_state::<IS_CLIENT>(&mut $scrp.stream_state);
    $cb($hdpm);
  }};
}

macro_rules! frame_params {
  ($cursor:expr, $frame:expr, $frame_len:expr, $is_data:expr) => {{
    let mut header = [0; 9];
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8] = &mut header;
    let [_, b9, b10, b11] = $frame_len.to_be_bytes();
    let [_, _, _, b12, b13, b14, b15, b16, b17] = $frame.bytes();
    *b0 = b9;
    *b1 = b10;
    *b2 = b11;
    *b3 = b12;
    *b4 = b13;
    *b5 = b14;
    *b6 = b15;
    *b7 = b16;
    *b8 = b17;
    let begin = *$cursor;
    *$cursor = $cursor.wrapping_add($frame_len);
    FrameParams { header, is_data: $is_data, range: [begin, *$cursor] }
  }};
}

use crate::{
  collections::{ArrayVectorU8, VectorUsize},
  http::{Headers, Trailers, U31},
  http2::{
    Http2Data, Http2Error, Http2Inner, Http2SendStatus,
    continuation_frame::ContinuationFrame,
    data_frame::DataFrame,
    headers_frame::HeadersFrame,
    hpack_encoder::HpackEncoder,
    hpack_static_headers::{HpackStaticRequestHeaders, HpackStaticResponseHeaders},
    http2_data::Http2DataPartsMut,
    misc::{process_higher_operation_err, protocol_err, scrp_mut, write_array},
    stream_state::StreamState,
    window::WindowsPair,
  },
  misc::Usize,
  net::StreamWriter,
  tls::{TlsCtx, TlsStreamWriter},
};
use core::{
  future::poll_fn,
  pin::pin,
  task::{Poll, Waker},
};

pub(crate) fn encode_headers<const IS_CLIENT: bool>(
  enc_buffer: &mut VectorUsize<u8>,
  headers: &Headers,
  hpack_enc: &mut HpackEncoder,
  (hsreqh, hsresph): (HpackStaticRequestHeaders<'_>, HpackStaticResponseHeaders),
) -> crate::Result<()> {
  enc_buffer.clear();
  match headers.trailers() {
    Trailers::None => {
      if IS_CLIENT {
        let bytes_len = hsreqh.bytes_len().wrapping_add(headers.bytes_len());
        hpack_enc.encode(enc_buffer, bytes_len, hsreqh.iter(), headers.iter())?;
      } else {
        let bytes_len = hsresph.bytes_len().wrapping_add(headers.bytes_len());
        hpack_enc.encode(enc_buffer, bytes_len, hsresph.iter(), headers.iter())?;
      }
    }
    Trailers::Mixed => {
      let iter = headers.iter().filter(|el| !el.is_trailer);
      if IS_CLIENT {
        let bytes_len = hsreqh.bytes_len().wrapping_add(headers.bytes_len());
        hpack_enc.encode(enc_buffer, bytes_len, hsreqh.iter(), iter)?;
      } else {
        let bytes_len = hsresph.bytes_len().wrapping_add(headers.bytes_len());
        hpack_enc.encode(enc_buffer, bytes_len, hsresph.iter(), iter)?;
      }
    }
    Trailers::Tail(idx) => {
      let iter = headers.iter().take(*Usize::from(idx));
      if IS_CLIENT {
        let bytes_len = hsreqh.bytes_len().wrapping_add(headers.bytes_len());
        hpack_enc.encode(enc_buffer, bytes_len, hsreqh.iter(), iter)?;
      } else {
        let bytes_len = hsresph.bytes_len().wrapping_add(headers.bytes_len());
        hpack_enc.encode(enc_buffer, bytes_len, hsresph.iter(), iter)?;
      }
    }
  }
  Ok(())
}

pub(crate) fn push_data(
  available_send: u32,
  data: &[u8],
  data_idx: &mut u32,
  frames: &mut ArrayVectorU8<FrameParams, 4>,
  is_eos: bool,
  max_frame_len: u32,
  stream_id: U31,
  wp: &mut WindowsPair<'_>,
) -> crate::Result<bool> {
  const fn should_stop(data: &[u8], frame: &mut DataFrame, is_eos: bool, idx: u32) -> bool {
    Usize::from_u32(idx).into_usize() >= data.len()
      && if is_eos {
        frame.set_eos();
        true
      } else {
        false
      }
  }

  if let Some(available_send_rest @ 1..=u32::MAX) = available_send.checked_sub(max_frame_len) {
    let (frame_first_len @ 1..=u32::MAX, right0) = split_bytes(data, *data_idx, max_frame_len)
    else {
      return Ok(false);
    };
    let mut frame_first = DataFrame::new(frame_first_len.into(), stream_id);
    let split_len = max_frame_len.min(available_send_rest);
    if let (frame_second_len @ 1..=u32::MAX, _) = split_bytes(right0, 0, split_len) {
      let mut frame_second = DataFrame::new(frame_second_len.into(), stream_id);
      let last_idx = data_idx.wrapping_add(frame_first_len).wrapping_add(frame_second_len);
      let should_stop = should_stop(data, &mut frame_second, is_eos, last_idx);
      frames.push(frame_params!(data_idx, frame_first, frame_first_len, true))?;
      frames.push(frame_params!(data_idx, frame_second, frame_second_len, true))?;
      wp.withdrawn_send(Some(stream_id), frame_first_len.wrapping_add(frame_second_len).into())?;
      Ok(should_stop)
    } else {
      wp.withdrawn_send(Some(stream_id), frame_first_len.into())?;
      let last_idx = data_idx.wrapping_add(frame_first_len);
      let should_stop = should_stop(data, &mut frame_first, is_eos, last_idx);
      frames.push(frame_params!(data_idx, frame_first, frame_first_len, true))?;
      Ok(should_stop)
    }
  } else {
    let (frame_first_len @ 1..=u32::MAX, _) = split_bytes(data, *data_idx, available_send) else {
      return Ok(false);
    };
    let mut frame_first = DataFrame::new(frame_first_len.into(), stream_id);
    wp.withdrawn_send(Some(stream_id), frame_first_len.into())?;
    let last_idx = data_idx.wrapping_add(frame_first_len);
    let should_stop = should_stop(data, &mut frame_first, is_eos, last_idx);
    frames.push(frame_params!(data_idx, frame_first, frame_first_len, true))?;
    Ok(should_stop)
  }
}

pub(crate) fn push_headers<const IS_CLIENT: bool>(
  enc_buffer: &[u8],
  frames: &mut ArrayVectorU8<FrameParams, 4>,
  hpack_idx: &mut u32,
  (hsreqh, hsresph): (HpackStaticRequestHeaders<'_>, HpackStaticResponseHeaders),
  is_eos: bool,
  max_frame_len: u32,
  stream_id: U31,
) -> crate::Result<bool> {
  let mut frame_first = HeadersFrame::new((hsreqh, hsresph), stream_id);
  let should_stop = if is_eos {
    frame_first.set_eos();
    true
  } else {
    false
  };
  push_headers_or_trailers(
    &mut frame_first,
    frames,
    hpack_idx,
    split_bytes(enc_buffer, 0, max_frame_len),
    max_frame_len,
    stream_id,
  )?;
  Ok(should_stop)
}

pub(crate) fn push_trailers(
  enc_buffer: &mut VectorUsize<u8>,
  frames: &mut ArrayVectorU8<FrameParams, 4>,
  headers: &Headers,
  hpack_enc: &mut HpackEncoder,
  hpack_idx: &mut u32,
  max_frame_len: u32,
  stream_id: U31,
) -> crate::Result<bool> {
  enc_buffer.clear();
  *hpack_idx = 0;
  encode_trailers(enc_buffer, headers, hpack_enc)?;
  let (left0 @ 1..=u32::MAX, right0) = split_bytes(enc_buffer, 0, max_frame_len) else {
    return Ok(false);
  };
  let mut frame_first = HeadersFrame::new(
    (HpackStaticRequestHeaders::EMPTY, HpackStaticResponseHeaders::EMPTY),
    stream_id,
  );
  frame_first.set_eos();
  push_headers_or_trailers(
    &mut frame_first,
    frames,
    hpack_idx,
    (left0, right0),
    max_frame_len,
    stream_id,
  )?;
  Ok(true)
}

/// A message is composed by header frames, data frames and trailer frames.
///
/// 1. Header (1), Continuation (0 | 1)
/// 2. Data (0+)
/// 3. Trailer (0 | 1), Continuation (0 | 1)
///
/// * Control frames like Settings or `WindowUpdate` are out of scope.
/// * At most one continuation frame can be sent
pub(crate) async fn send_msg<SW, TCX, const IS_CLIENT: bool>(
  data: &[u8],
  enc_buffer: &mut VectorUsize<u8>,
  headers: &Headers,
  inner: &Http2Inner<SW, TCX, IS_CLIENT>,
  (hsreqh, hsresph): (HpackStaticRequestHeaders<'_>, HpackStaticResponseHeaders),
  stream_id: U31,
  mut cb: impl FnMut(Http2DataPartsMut<'_, IS_CLIENT>),
) -> crate::Result<Http2SendStatus>
where
  SW: StreamWriter,
  TCX: TlsCtx,
{
  enc_buffer.clear();
  let fut = async {
    let mut data_idx = 0;
    let mut frames = ArrayVectorU8::new();
    let mut hd_guard_pin = pin!(inner.hd.lock());
    let mut hpack_idx = 0;
    let hss = loop {
      let state = poll_fn(|cx| {
        let state = do_send_msg::<IS_CLIENT>(
          data,
          &mut data_idx,
          enc_buffer,
          &mut frames,
          &mut *lock_pin!(cx, inner.hd, hd_guard_pin),
          headers,
          &mut hpack_idx,
          (hsreqh, hsresph),
          stream_id,
          cx.waker(),
          &mut cb,
        )?;
        if let SendMsgState::NeedsMoreWindow = state {
          return Poll::Pending;
        }
        Poll::Ready(Ok::<_, crate::Error>(state))
      })
      .await?;
      let should_stop = match state {
        SendMsgState::ClosedStream => break Http2SendStatus::ClosedStream,
        SendMsgState::Finished | SendMsgState::NeedsMoreWindow => break Http2SendStatus::Ok,
        SendMsgState::GeneratedData(should_stop) | SendMsgState::GeneratedHeaders(should_stop) => {
          should_stop
        }
        SendMsgState::GeneratedFastPath | SendMsgState::GeneratedTrailers => true,
        SendMsgState::GeneratedHeadersAndData(should_stop) => should_stop,
      };
      write_frames::<_, _, IS_CLIENT>(
        (enc_buffer.as_ref(), data),
        &frames,
        &mut *inner.wd.lock().await,
      )
      .await?;
      if should_stop {
        break Http2SendStatus::Ok;
      }
    };
    _trace!("Message has been sent");
    Ok(hss)
  };
  let rslt = fut.await;
  enc_buffer.clear();
  if let Err(err) = &rslt {
    process_higher_operation_err(err, inner).await;
  }
  rslt
}

pub(crate) async fn write_frames<SW, TCX, const IS_CLIENT: bool>(
  (header, data): (&[u8], &[u8]),
  frames: &ArrayVectorU8<FrameParams, 4>,
  stream_writer: &mut TlsStreamWriter<SW, TCX, IS_CLIENT>,
) -> crate::Result<()>
where
  SW: StreamWriter,
  TCX: TlsCtx,
{
  fn get<'bytes>(
    (header, data): (&'bytes [u8], &'bytes [u8]),
    params: &FrameParams,
  ) -> &'bytes [u8] {
    let [begin, end] = params.range;
    let range = *Usize::from(begin)..*Usize::from(end);
    let opt = if params.is_data { data.get(range) } else { header.get(range) };
    opt.unwrap_or_default()
  }

  match frames.as_ref() {
    [b0] => {
      let a_bytes = get((header, data), b0);
      write_array([&b0.header, a_bytes], stream_writer).await?;
    }
    [b0, b1] => {
      let a_bytes = get((header, data), b0);
      let b_bytes = get((header, data), b1);
      write_array([&b0.header, a_bytes, &b1.header, b_bytes], stream_writer).await?;
    }
    [b0, b1, b2] => {
      let a_bytes = get((header, data), b0);
      let b_bytes = get((header, data), b1);
      let c_bytes = get((header, data), b2);
      let array = [&b0.header, a_bytes, &b1.header, b_bytes, &b2.header, c_bytes];
      write_array(array, stream_writer).await?;
    }
    [b0, b1, b2, b3] => {
      let a_bytes = get((header, data), b0);
      let b_bytes = get((header, data), b1);
      let c_bytes = get((header, data), b2);
      let d_bytes = get((header, data), b3);
      write_array(
        [&b0.header, a_bytes, &b1.header, b_bytes, &b2.header, c_bytes, &b3.header, d_bytes],
        stream_writer,
      )
      .await?;
    }
    _ => {}
  }
  Ok(())
}

fn change_final_stream_state<const IS_CLIENT: bool>(stream_state: &mut StreamState) {
  *stream_state = if IS_CLIENT { StreamState::HalfClosedLocal } else { StreamState::Closed };
}

fn change_initial_stream_state<const IS_CLIENT: bool>(stream_state: &mut StreamState) {
  if IS_CLIENT {
    *stream_state = StreamState::Open;
  }
}

fn data_frame_len(bytes_len: usize) -> u32 {
  u32::try_from(bytes_len).unwrap_or_default()
}

fn do_send_msg<const IS_CLIENT: bool>(
  data: &[u8],
  data_idx: &mut u32,
  enc_buffer: &mut VectorUsize<u8>,
  frames: &mut ArrayVectorU8<FrameParams, 4>,
  hd: &mut Http2Data<IS_CLIENT>,
  headers: &Headers,
  hpack_idx: &mut u32,
  (hsreqh, hsresph): (HpackStaticRequestHeaders<'_>, HpackStaticResponseHeaders),
  stream_id: U31,
  waker: &Waker,
  cb: &mut impl FnMut(Http2DataPartsMut<'_, IS_CLIENT>),
) -> crate::Result<SendMsgState> {
  frames.clear();
  let hdpm = hd.parts_mut();
  let scrp = scrp_mut(&mut hdpm.hb.scrps, stream_id)?;
  if !scrp.is_stream_open {
    return Ok(SendMsgState::ClosedStream);
  }
  if !scrp.stream_state.can_send::<IS_CLIENT>() {
    return Err(protocol_err(Http2Error::InvalidSendStreamState));
  }
  let mut wp = WindowsPair::new(hdpm.windows, &mut scrp.windows);
  let mut ctx = SendMsgCtx {
    data,
    data_idx,
    enc_buffer,
    frames,
    headers,
    hpack_idx,
    hsreqh,
    hsresph,
    stream_id,
    waker,
  };

  let Ok(available_send @ 1..=u32::MAX) = u32::try_from(wp.available_send()) else {
    let (state, finalize) = send_without_window::<IS_CLIENT>(
      &mut ctx,
      &mut hdpm.hb.hpack_enc,
      hdpm.hps.max_frame_len,
      &mut scrp.stream_state,
      &mut scrp.waker,
    )?;
    if finalize {
      final_generic_calls!(cb, hdpm, scrp);
    }
    return Ok(state);
  };

  if ctx.enc_buffer.is_empty() {
    let (state, finalize) = send_first_payload::<IS_CLIENT>(
      &mut ctx,
      available_send,
      &mut hdpm.hb.hpack_enc,
      hdpm.hps.max_frame_len,
      &mut wp,
      &mut scrp.stream_state,
      &mut scrp.waker,
    )?;
    if finalize {
      final_generic_calls!(cb, hdpm, scrp);
    }
    return Ok(state);
  }

  if *Usize::from(*ctx.data_idx) < ctx.data.len() {
    let (state, finalize) = send_data_continuation(
      &mut ctx,
      available_send,
      hdpm.hps.max_frame_len,
      &mut wp,
      &mut scrp.waker,
    )?;
    if finalize {
      final_generic_calls!(cb, hdpm, scrp);
    }
    return Ok(state);
  }

  if send_trailers(&mut ctx, &mut hdpm.hb.hpack_enc, hdpm.hps.max_frame_len)? {
    final_generic_calls!(cb, hdpm, scrp);
    return Ok(SendMsgState::GeneratedTrailers);
  }

  Ok(SendMsgState::Finished)
}

fn encode_trailers(
  enc_buffer: &mut VectorUsize<u8>,
  headers: &Headers,
  hpack_enc: &mut HpackEncoder,
) -> crate::Result<()> {
  match headers.trailers() {
    Trailers::None => {}
    Trailers::Mixed => {
      hpack_enc.encode(
        enc_buffer,
        headers.bytes_len(),
        [],
        headers.iter().filter(|el| el.is_trailer),
      )?;
    }
    Trailers::Tail(idx) => {
      hpack_enc.encode(
        enc_buffer,
        headers.bytes_len(),
        [],
        headers.iter().skip(*Usize::from(idx)),
      )?;
    }
  }
  Ok(())
}

fn has_delimited_bytes(bytes: &[u8], available_len: u32) -> Option<U31> {
  if !bytes.is_empty() && bytes.len() <= *Usize::from(available_len) {
    return Some(U31::from_u32(u32::try_from(bytes.len()).ok()?));
  }
  None
}

fn is_eos(data: &[u8], data_idx: u32, headers: &Headers) -> bool {
  *Usize::from(data_idx) >= data.len() && !headers.trailers().has_any()
}

fn push_fast_path<const IS_CLIENT: bool>(
  available_send: u32,
  data: &[u8],
  data_idx: &mut u32,
  enc_buffer: &mut VectorUsize<u8>,
  frames: &mut ArrayVectorU8<FrameParams, 4>,
  headers: &Headers,
  hpack_enc: &mut HpackEncoder,
  hpack_idx: &mut u32,
  (hsreqh, hsresph): (HpackStaticRequestHeaders<'_>, HpackStaticResponseHeaders),
  max_frame_len: u32,
  stream_id: U31,
  wp: &mut WindowsPair<'_>,
) -> crate::Result<()> {
  encode_headers::<IS_CLIENT>(enc_buffer, headers, hpack_enc, (hsreqh, hsresph))?;
  let Some(data_len) = has_delimited_bytes(data, available_send.min(max_frame_len)) else {
    return Ok(());
  };
  if headers.trailers().has_any() {
    let idx = enc_buffer.len();
    encode_trailers(enc_buffer, headers, hpack_enc)?;
    let Some((headers_bytes, trailers_bytes)) = enc_buffer.split_at_checked(idx) else {
      enc_buffer.truncate(idx);
      return Ok(());
    };
    let Some(_) = has_delimited_bytes(headers_bytes, max_frame_len) else {
      enc_buffer.truncate(idx);
      return Ok(());
    };
    let Some(_) = has_delimited_bytes(trailers_bytes, max_frame_len) else {
      enc_buffer.truncate(idx);
      return Ok(());
    };
    let mut frame_first = HeadersFrame::new((hsreqh, hsresph), stream_id);
    let frame_second = DataFrame::new(data_len, stream_id);
    let mut frame_third = HeadersFrame::new(
      (HpackStaticRequestHeaders::EMPTY, HpackStaticResponseHeaders::EMPTY),
      stream_id,
    );
    frame_first.set_eoh();
    frame_third.set_eoh();
    frame_third.set_eos();
    frames.push(frame_params!(
      hpack_idx,
      frame_first,
      data_frame_len(headers_bytes.len()),
      false
    ))?;
    frames.push(frame_params!(data_idx, frame_second, data_len.u32(), true))?;
    frames.push(frame_params!(
      hpack_idx,
      frame_third,
      data_frame_len(trailers_bytes.len()),
      false
    ))?;
  } else {
    let Some(_) = has_delimited_bytes(enc_buffer, max_frame_len) else {
      return Ok(());
    };
    let mut frame_first = HeadersFrame::new((hsreqh, hsresph), stream_id);
    let mut frame_second = DataFrame::new(data_len, stream_id);
    frame_first.set_eoh();
    frame_second.set_eos();
    frames.push(frame_params!(hpack_idx, frame_first, data_frame_len(enc_buffer.len()), false))?;
    frames.push(frame_params!(data_idx, frame_second, data_len.u32(), true))?;
  }
  wp.withdrawn_send(Some(stream_id), data_len)?;
  Ok(())
}

fn push_headers_or_trailers(
  frame_first: &mut HeadersFrame<'_>,
  frames: &mut ArrayVectorU8<FrameParams, 4>,
  hpack_idx: &mut u32,
  (left0_len, right0): (u32, &[u8]),
  max_frame_len: u32,
  stream_id: U31,
) -> crate::Result<()> {
  if let (left1_len @ 1..=u32::MAX, right1) = split_bytes(right0, 0, max_frame_len) {
    let mut frame_second = ContinuationFrame::new(stream_id);
    if !right1.is_empty() {
      return Err(protocol_err(Http2Error::HeadersOverflow));
    }
    frame_second.set_eoh();
    frames.push(frame_params!(hpack_idx, frame_first, left0_len, false))?;
    frames.push(frame_params!(hpack_idx, frame_second, left1_len, false))?;
  } else {
    frame_first.set_eoh();
    frames.push(frame_params!(hpack_idx, frame_first, left0_len, false))?;
  }
  Ok(())
}

fn send_data_continuation(
  ctx: &mut SendMsgCtx<'_>,
  available_send: u32,
  max_frame_len: u32,
  wp: &mut WindowsPair<'_>,
  stream_waker: &mut Waker,
) -> crate::Result<(SendMsgState, bool)> {
  let should_stop = push_data(
    available_send,
    ctx.data,
    ctx.data_idx,
    ctx.frames,
    !ctx.headers.trailers().has_any(),
    max_frame_len,
    ctx.stream_id,
    wp,
  )?;
  if !should_stop {
    stream_waker.clone_from(ctx.waker);
    if wp.available_send() > 0 {
      ctx.waker.wake_by_ref();
    }
  }
  Ok((SendMsgState::GeneratedData(should_stop), should_stop))
}

fn send_first_payload<const IS_CLIENT: bool>(
  ctx: &mut SendMsgCtx<'_>,
  available_send: u32,
  hpack_enc: &mut HpackEncoder,
  max_frame_len: u32,
  wp: &mut WindowsPair<'_>,
  stream_state: &mut StreamState,
  stream_waker: &mut Waker,
) -> crate::Result<(SendMsgState, bool)> {
  push_fast_path::<IS_CLIENT>(
    available_send,
    ctx.data,
    ctx.data_idx,
    ctx.enc_buffer,
    ctx.frames,
    ctx.headers,
    hpack_enc,
    ctx.hpack_idx,
    (ctx.hsreqh, ctx.hsresph),
    max_frame_len,
    ctx.stream_id,
    wp,
  )?;
  if !ctx.frames.is_empty() {
    return Ok((SendMsgState::GeneratedFastPath, true));
  }
  let should_stop_from_headers = push_headers::<IS_CLIENT>(
    ctx.enc_buffer,
    ctx.frames,
    ctx.hpack_idx,
    (ctx.hsreqh, ctx.hsresph),
    is_eos(ctx.data, *ctx.data_idx, ctx.headers),
    max_frame_len,
    ctx.stream_id,
  )?;
  if should_stop_from_headers {
    return Ok((SendMsgState::GeneratedHeaders(true), true));
  }
  change_initial_stream_state::<IS_CLIENT>(stream_state);
  let should_stop_from_data = push_data(
    available_send,
    ctx.data,
    ctx.data_idx,
    ctx.frames,
    !ctx.headers.trailers().has_any(),
    max_frame_len,
    ctx.stream_id,
    wp,
  )?;
  if !should_stop_from_data {
    stream_waker.clone_from(ctx.waker);
    if wp.available_send() > 0 {
      ctx.waker.wake_by_ref();
    }
  }
  Ok((SendMsgState::GeneratedHeadersAndData(should_stop_from_data), should_stop_from_data))
}

fn send_trailers(
  ctx: &mut SendMsgCtx<'_>,
  hpack_enc: &mut HpackEncoder,
  max_frame_len: u32,
) -> crate::Result<bool> {
  if !ctx.headers.trailers().has_any() {
    return Ok(false);
  }
  push_trailers(
    ctx.enc_buffer,
    ctx.frames,
    ctx.headers,
    hpack_enc,
    ctx.hpack_idx,
    max_frame_len,
    ctx.stream_id,
  )
}

fn send_without_window<const IS_CLIENT: bool>(
  ctx: &mut SendMsgCtx<'_>,
  hpack_enc: &mut HpackEncoder,
  max_frame_len: u32,
  stream_state: &mut StreamState,
  stream_waker: &mut Waker,
) -> crate::Result<(SendMsgState, bool)> {
  if !ctx.enc_buffer.is_empty() {
    stream_waker.clone_from(ctx.waker);
    return Ok((SendMsgState::NeedsMoreWindow, false));
  }
  encode_headers::<IS_CLIENT>(ctx.enc_buffer, ctx.headers, hpack_enc, (ctx.hsreqh, ctx.hsresph))?;
  let should_stop = push_headers::<IS_CLIENT>(
    ctx.enc_buffer,
    ctx.frames,
    ctx.hpack_idx,
    (ctx.hsreqh, ctx.hsresph),
    is_eos(ctx.data, *ctx.data_idx, ctx.headers),
    max_frame_len,
    ctx.stream_id,
  )?;
  if should_stop {
    Ok((SendMsgState::GeneratedHeaders(true), true))
  } else {
    change_initial_stream_state::<IS_CLIENT>(stream_state);
    stream_waker.clone_from(ctx.waker);
    Ok((SendMsgState::GeneratedHeaders(false), false))
  }
}

fn split_bytes(bytes: &[u8], begin: u32, len: u32) -> (u32, &[u8]) {
  if let Some(rest @ [_not_empty, ..]) = bytes.get(*Usize::from(begin)..) {
    if let Some((lhs, rhs)) = rest.split_at_checked(*Usize::from(len)) {
      (data_frame_len(lhs.len()), rhs)
    } else {
      (data_frame_len(rest.len()), &[])
    }
  } else {
    (0, &[])
  }
}

#[derive(Clone, Copy, Debug)]
enum SendMsgState {
  ClosedStream,
  Finished,
  GeneratedData(bool),
  GeneratedFastPath,
  GeneratedHeaders(bool),
  GeneratedHeadersAndData(bool),
  GeneratedTrailers,
  NeedsMoreWindow,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameParams {
  header: [u8; 9],
  is_data: bool,
  range: [u32; 2],
}

struct SendMsgCtx<'any> {
  data: &'any [u8],
  data_idx: &'any mut u32,
  enc_buffer: &'any mut VectorUsize<u8>,
  frames: &'any mut ArrayVectorU8<FrameParams, 4>,
  headers: &'any Headers,
  hpack_idx: &'any mut u32,
  hsreqh: HpackStaticRequestHeaders<'any>,
  hsresph: HpackStaticResponseHeaders,
  stream_id: U31,
  waker: &'any Waker,
}
