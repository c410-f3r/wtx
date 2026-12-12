use crate::{
  codec::CodecController,
  smtp::smtp_cc_wrappers::{_SmtpEncodeWrapper, SmtpDecodeWrapper},
};

pub(crate) struct _SmtpCc;

impl CodecController for _SmtpCc {
  type DecodeWrapper<'inner, 'outer, 'misc>
    = SmtpDecodeWrapper<'inner, 'outer>
  where
    'inner: 'outer;
  type Error = crate::Error;
  type EncodeWrapper<'inner, 'outer, 'misc>
    = _SmtpEncodeWrapper<'inner>
  where
    'inner: 'outer;
}
