use bytes::{Bytes, BytesMut};
use redis_protocol::resp3::{
    decode::{complete::decode, streaming::decode_bytes_mut},
    types::OwnedFrame,
};
use std::io;
use tokio_util::codec::{Decoder, Encoder};

#[derive(Debug, Default)]
pub struct RespCodec;

impl Decoder for RespCodec {
    type Item = Bytes;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if src.is_empty() {
            return Ok(None);
        }
        match decode_bytes_mut(src) {
            Ok(Some((_frame, _consumed, raw))) => Ok(Some(raw)),
            Ok(None) => Ok(None),
            Err(error) => Err(io::Error::new(io::ErrorKind::InvalidData, error)),
        }
    }
}

impl Encoder<Bytes> for RespCodec {
    type Error = io::Error;

    fn encode(&mut self, item: Bytes, dst: &mut BytesMut) -> Result<(), Self::Error> {
        dst.extend_from_slice(&item);
        Ok(())
    }
}

pub(crate) fn command_name(frame: &Bytes) -> io::Result<Option<String>> {
    let Some((parsed, _consumed)) =
        decode(frame).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?
    else {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "incomplete RESP frame",
        ));
    };
    let OwnedFrame::Array { data, .. } = parsed else {
        return Ok(None);
    };
    let Some(OwnedFrame::BlobString { data, .. }) = data.first() else {
        return Ok(None);
    };
    String::from_utf8(data.to_vec())
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

#[cfg(test)]
mod tests {
    use super::{RespCodec, command_name};
    use bytes::{Bytes, BytesMut};
    use rstest::rstest;
    use tokio_util::codec::Decoder;

    #[test]
    fn decodes_a_bulk_array_without_changing_any_bytes() {
        let bytes = b"*2\r\n$3\r\nGET\r\n$3\r\nkey\r\n";
        let mut codec = RespCodec;
        let mut buffer = BytesMut::from(&bytes[..]);
        assert_eq!(
            codec.decode(&mut buffer).unwrap().unwrap(),
            Bytes::from_static(bytes)
        );
        assert!(buffer.is_empty());
    }

    #[rstest]
    #[case(b"*1\r\n$4\r\nPiNg\r\n", Some("PiNg"))]
    #[case(b"+PONG\r\n", None)]
    fn extracts_command_name(#[case] input: &[u8], #[case] expected: Option<&str>) {
        assert_eq!(
            command_name(&Bytes::copy_from_slice(input)).unwrap(),
            expected.map(str::to_owned)
        );
    }

    #[test]
    fn decodes_nested_resp3_aggregate_responses_losslessly() {
        let bytes = b"%1\r\n+key\r\n*2\r\n:1\r\n:2\r\n";
        let mut codec = RespCodec;
        let mut buffer = BytesMut::from(&bytes[..]);
        assert_eq!(
            codec.decode(&mut buffer).unwrap().unwrap(),
            Bytes::from_static(bytes)
        );
    }
}
