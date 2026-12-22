use std::{net::UdpSocket, time::Duration};
pub fn query(addr: &str) -> Option<(String, String, String)> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    s.connect(addr).ok()?;
    let mut req = b"\xff\xff\xff\xffTSource Engine Query\0".to_vec();
    let mut buf = [0; 65535];
    s.send(&req).ok()?;
    let mut n = s.recv(&mut buf).ok()?;
    if n == 9 && buf.starts_with(b"\xff\xff\xff\xffA") {
        req.extend(&buf[5..9]);
        s.send(&req).ok()?;
        n = s.recv(&mut buf).ok()?
    }
    parse(&buf[..n])
}
fn parse(b: &[u8]) -> Option<(String, String, String)> {
    let mut parts = b
        .strip_prefix(b"\xff\xff\xff\xffI")?
        .get(1..)?
        .splitn(5, |x| *x == 0);
    let name = String::from_utf8_lossy(parts.next()?).into_owned();
    let map = String::from_utf8_lossy(parts.next()?).into_owned();
    let folder = parts.next()?;
    parts.next()?;
    let counts = parts.next()?.get(..4)?;
    if !folder.eq_ignore_ascii_case(b"rust")
        && u16::from_le_bytes([counts[0], counts[1]]) != 252490u32 as u16
    {
        return None;
    }
    Some((name, map, format!("{}/{} players", counts[2], counts[3])))
}
#[test]
fn info() {
    assert!(parse(b"bad").is_none());
    assert_eq!(
        parse(b"\xff\xff\xff\xffI\x11Test\0Island\0rust\0Rust\0\0\0\x12\x64")
            .unwrap()
            .2,
        "18/100 players"
    );
}
