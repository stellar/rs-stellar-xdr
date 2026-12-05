#![cfg(feature = "std")]
use crate::{Error, Frame, Limited, Limits, PublicKey, ReadXdr, Uint256, WriteXdr};
use std::io::Cursor;

// Frames wrap XDR messages, and have a four byte header that holds a length and
// the high bit indicates if there are more fragments for the current frame.

#[test]
fn frame_read_last_fragment() {
    let pk = PublicKey::PublicKeyTypeEd25519(Uint256([1; 32]));
    let msg = pk.to_xdr(Limits::none()).unwrap();

    let mut bytes = vec![];

    // Header: last-fragment bit set, followed by the length of the message.
    let header = 0x8000_0000 | u32::try_from(msg.len()).unwrap();
    bytes.extend_from_slice(&header.to_be_bytes());
    bytes.extend_from_slice(&msg);

    // Test decoding - expect successful decoding.
    let v = Frame::<PublicKey>::from_xdr(&bytes, Limits::none());
    assert_eq!(v, Ok(Frame(pk)));
}

#[test]
fn frame_read_non_last_fragment_unsupported() {
    let pk = PublicKey::PublicKeyTypeEd25519(Uint256([1; 32]));
    let msg = pk.to_xdr(Limits::none()).unwrap();

    let mut bytes = vec![];

    // Header: last-fragment bit not set, followed by the length of the message.
    let header = u32::try_from(msg.len()).unwrap();
    bytes.extend_from_slice(&header.to_be_bytes());
    bytes.extend_from_slice(&msg);

    // Test decoding - expect error because multi-fragment frames are unsupported.
    let v = Frame::<PublicKey>::from_xdr(&bytes, Limits::none());
    assert_eq!(v, Err(Error::Unsupported));
}

#[test]
fn frame_read_multi_frame() {
    let pk1 = PublicKey::PublicKeyTypeEd25519(Uint256([1; 32]));
    let msg1 = pk1.to_xdr(Limits::none()).unwrap();
    let pk2 = PublicKey::PublicKeyTypeEd25519(Uint256([2; 32]));
    let msg2 = pk2.to_xdr(Limits::none()).unwrap();
    let pk3 = PublicKey::PublicKeyTypeEd25519(Uint256([3; 32]));
    let msg3 = pk3.to_xdr(Limits::none()).unwrap();

    let mut bytes = vec![];

    // Multiple messages, each with their own header.
    let header1 = 0x8000_0000 | u32::try_from(msg1.len()).unwrap();
    bytes.extend_from_slice(&header1.to_be_bytes());
    bytes.extend_from_slice(&msg1);
    let header2 = 0x8000_0000 | u32::try_from(msg2.len()).unwrap();
    bytes.extend_from_slice(&header2.to_be_bytes());
    bytes.extend_from_slice(&msg2);
    let header3 = 0x8000_0000 | u32::try_from(msg3.len()).unwrap();
    bytes.extend_from_slice(&header3.to_be_bytes());
    bytes.extend_from_slice(&msg3);

    // Test decoding - expect successful decoding of all then EOF.
    let mut cursor = Cursor::new(bytes);
    let mut limited = Limited::new(&mut cursor, Limits::none());
    let v1 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v1, Ok(Frame(pk1)));
    let v2 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v2, Ok(Frame(pk2)));
    let v3 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v3, Ok(Frame(pk3.clone())));
    let v4 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v4, Err(Error::Io(std::io::ErrorKind::UnexpectedEof.into())));
}

#[test]
fn frame_read_multi_frame_with_incorrect_len_in_header() {
    let pk1 = PublicKey::PublicKeyTypeEd25519(Uint256([1; 32]));
    let msg1 = pk1.to_xdr(Limits::none()).unwrap();
    let pk2 = PublicKey::PublicKeyTypeEd25519(Uint256([2; 32]));
    let msg2 = pk2.to_xdr(Limits::none()).unwrap();
    let pk3 = PublicKey::PublicKeyTypeEd25519(Uint256([3; 32]));
    let msg3 = pk3.to_xdr(Limits::none()).unwrap();

    let mut bytes = vec![];

    // Multiple messages, each with their own header.
    // First header contains the second header with its length.
    let header1 = 0x8000_0000 | u32::try_from(msg1.len() + 4 + msg2.len()).unwrap();
    bytes.extend_from_slice(&header1.to_be_bytes());
    bytes.extend_from_slice(&msg1);
    let header2 = 0x8000_0000 | u32::try_from(msg2.len()).unwrap();
    bytes.extend_from_slice(&header2.to_be_bytes());
    bytes.extend_from_slice(&msg2);
    let header3 = 0x8000_0000 | u32::try_from(msg3.len()).unwrap();
    bytes.extend_from_slice(&header3.to_be_bytes());
    bytes.extend_from_slice(&msg3);

    // Test decoding - expect successful decoding of all then EOF.
    let mut cursor = Cursor::new(bytes);
    let mut limited = Limited::new(&mut cursor, Limits::none());
    let v1 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v1, Ok(Frame(pk1)));
    // Frame 2 should be skipped because it is part of frame 1 and any remaining unconsumed bytes in
    // a frame are ignored, which is the behaviour of stellar-core xdrpp parser.
    let v3 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v3, Ok(Frame(pk3.clone())));
    let v4 = Frame::<PublicKey>::read_xdr(&mut limited);
    assert_eq!(v4, Err(Error::Io(std::io::ErrorKind::UnexpectedEof.into())));
}

#[test]
fn frame_read_rejects_oversized_header_without_draining_stream() {
    struct CountingReader<R> {
        inner: R,
        bytes_read: usize,
    }

    impl<R: std::io::Read> std::io::Read for CountingReader<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.inner.read(buf)?;
            self.bytes_read += n;
            Ok(n)
        }
    }

    // Last-fragment frame header declaring maximum length (2 GiB - 1), backed by
    // 64 KiB of trailing bytes so the test stays fast even if the stream were drained.
    let header = 0xffff_ffff_u32.to_be_bytes();
    let stream = std::io::Read::chain(
        Cursor::new(header),
        std::io::Read::take(std::io::repeat(0u8), 65_536),
    );
    let mut reader = CountingReader {
        inner: stream,
        bytes_read: 0,
    };
    let mut limited = Limited::new(&mut reader, Limits::len(16));

    let res = Frame::<u32>::read_xdr(&mut limited);
    assert_eq!(res, Err(Error::LengthLimitExceeded));
    assert_eq!(
        reader.bytes_read, 4,
        "must reject after reading only the 4-byte header without draining payload/padding"
    );

    // Exact boundary check: 4-byte header + 4-byte u32 + 4-byte trailing padding = 12 bytes.
    let mut exact_frame = Vec::new();
    exact_frame.extend_from_slice(&(0x8000_0000_u32 | 8).to_be_bytes());
    exact_frame.extend_from_slice(&42u32.to_be_bytes());
    exact_frame.extend_from_slice(&[0u8; 4]);

    let mut exact_reader = CountingReader {
        inner: Cursor::new(&exact_frame),
        bytes_read: 0,
    };
    assert_eq!(
        Frame::<u32>::read_xdr(&mut Limited::new(&mut exact_reader, Limits::len(12))),
        Ok(Frame(42))
    );
    assert_eq!(exact_reader.bytes_read, 12);

    let mut short_limit_reader = CountingReader {
        inner: Cursor::new(&exact_frame),
        bytes_read: 0,
    };
    assert_eq!(
        Frame::<u32>::read_xdr(&mut Limited::new(&mut short_limit_reader, Limits::len(11))),
        Err(Error::LengthLimitExceeded)
    );
    assert_eq!(short_limit_reader.bytes_read, 4);
}
