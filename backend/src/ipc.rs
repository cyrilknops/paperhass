//! AppLoad backend protocol.
//!
//! AppLoad starts the backend with `argv[1]` = path of a unix socket
//! (SOCK_SEQPACKET). Each message is two packets: a header
//! `{ msg_type: u32, length: u32 }` in native byte order, then `length`
//! bytes of UTF-8 payload (no second packet when `length == 0`).
//! This matches `backends/appload-clients/rust-backend` in asivery/rm-appload.

use anyhow::{bail, Context, Result};
use std::mem;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

pub const MAX_PACKAGE_SIZE: usize = 10 * 1024 * 1024;
pub const MSG_SYSTEM_TERMINATE: u32 = 0xFFFF_FFFF;
pub const MSG_SYSTEM_NEW_COORDINATOR: u32 = 0xFFFF_FFFE;

#[derive(Debug, Clone, PartialEq)]
pub struct IpcMessage {
    pub msg_type: u32,
    pub contents: String,
}

#[repr(C)]
#[derive(Default)]
struct Header {
    msg_type: u32,
    length: u32,
}

/// Cloneable sender. Writes are serialised so header and payload stay together.
#[derive(Clone)]
pub struct IpcSender {
    fd: Arc<Mutex<i32>>,
}

impl IpcSender {
    pub fn send(&self, msg_type: u32, contents: &str) -> Result<()> {
        let fd = self
            .fd
            .lock()
            .map_err(|_| anyhow::anyhow!("ipc lock poisoned"))?;
        send_raw(*fd, msg_type, contents.as_bytes())
    }

    pub fn send_json<T: serde::Serialize>(&self, msg_type: u32, value: &T) -> Result<()> {
        self.send(msg_type, &serde_json::to_string(value)?)
    }
}

fn send_raw(fd: i32, msg_type: u32, data: &[u8]) -> Result<()> {
    if data.len() > MAX_PACKAGE_SIZE {
        bail!("message too large: {} bytes", data.len());
    }
    let header = Header {
        msg_type,
        length: data.len() as u32,
    };
    let n = unsafe {
        libc::send(
            fd,
            &header as *const _ as *const libc::c_void,
            mem::size_of::<Header>(),
            0,
        )
    };
    if n == -1 {
        return Err(std::io::Error::last_os_error()).context("send header");
    }
    if !data.is_empty() {
        let n = unsafe { libc::send(fd, data.as_ptr() as *const libc::c_void, data.len(), 0) };
        if n == -1 {
            return Err(std::io::Error::last_os_error()).context("send payload");
        }
    }
    Ok(())
}

/// Connect to the AppLoad socket.
pub fn connect(path: &str) -> Result<i32> {
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET, 0) };
    if fd == -1 {
        return Err(std::io::Error::last_os_error()).context("socket");
    }
    let mut addr: libc::sockaddr_un = unsafe { mem::zeroed() };
    addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let bytes = path.as_bytes();
    if bytes.len() >= addr.sun_path.len() {
        bail!("socket path too long");
    }
    for (i, b) in bytes.iter().enumerate() {
        addr.sun_path[i] = *b as libc::c_char;
    }
    let r = unsafe {
        libc::connect(
            fd,
            &addr as *const _ as *const libc::sockaddr,
            mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
        )
    };
    if r != 0 {
        unsafe { libc::close(fd) };
        return Err(std::io::Error::last_os_error()).with_context(|| format!("connect {path}"));
    }
    Ok(fd)
}

/// Start a reader thread on `fd`. Messages arrive on the returned channel.
/// When the socket closes, a `MSG_SYSTEM_TERMINATE` message is sent and the channel closes.
pub fn start(fd: i32) -> (IpcSender, mpsc::UnboundedReceiver<IpcMessage>) {
    let (tx, rx) = mpsc::unbounded_channel();
    std::thread::Builder::new()
        .name("appload-ipc".into())
        .spawn(move || {
            let mut buf = vec![0u8; MAX_PACKAGE_SIZE];
            loop {
                let mut header = Header::default();
                let n = unsafe {
                    libc::recv(
                        fd,
                        &mut header as *mut _ as *mut libc::c_void,
                        mem::size_of::<Header>(),
                        0,
                    )
                };
                if n < 1 {
                    break;
                }
                let len = header.length as usize;
                if len > MAX_PACKAGE_SIZE {
                    eprintln!("[ipc] message too large ({len}), closing");
                    break;
                }
                // AppLoad always sends the payload as a second packet, also when it is empty
                // (a zero-length datagram). So always read it; 0 bytes is valid when len == 0.
                let n =
                    unsafe { libc::recv(fd, buf.as_mut_ptr() as *mut libc::c_void, len.max(1), 0) };
                if n < 0 || (n == 0 && len > 0) {
                    break;
                }
                let contents = String::from_utf8_lossy(&buf[..n as usize]).into_owned();
                if tx
                    .send(IpcMessage {
                        msg_type: header.msg_type,
                        contents,
                    })
                    .is_err()
                {
                    break;
                }
            }
            let _ = tx.send(IpcMessage {
                msg_type: MSG_SYSTEM_TERMINATE,
                contents: String::new(),
            });
        })
        .expect("spawn ipc thread");
    (
        IpcSender {
            fd: Arc::new(Mutex::new(fd)),
        },
        rx,
    )
}

#[cfg(test)]
pub(crate) fn socketpair() -> (i32, i32) {
    let mut fds = [0i32; 2];
    let r = unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET, 0, fds.as_mut_ptr()) };
    assert_eq!(r, 0);
    (fds[0], fds[1])
}

#[cfg(test)]
/// Exactly what AppLoad (src/management.cpp) sends: header, then a payload packet even when empty.
pub(crate) fn appload_send(fd: i32, msg_type: u32, data: &[u8]) {
    let header = Header {
        msg_type,
        length: data.len() as u32,
    };
    unsafe {
        assert!(
            libc::send(
                fd,
                &header as *const _ as *const libc::c_void,
                mem::size_of::<Header>(),
                0
            ) > 0
        );
        assert!(libc::send(fd, data.as_ptr() as *const libc::c_void, data.len(), 0) >= 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn round_trip_over_seqpacket() {
        let (a, b) = socketpair();
        let (tx_a, mut rx_a) = start(a);
        let (tx_b, mut rx_b) = start(b);

        tx_a.send(7, "hello").unwrap();
        tx_b.send_json(9, &serde_json::json!({"x": 1})).unwrap();

        assert_eq!(
            rx_b.recv().await.unwrap(),
            IpcMessage {
                msg_type: 7,
                contents: "hello".into()
            }
        );
        assert_eq!(
            rx_a.recv().await.unwrap(),
            IpcMessage {
                msg_type: 9,
                contents: r#"{"x":1}"#.into()
            }
        );
    }

    #[tokio::test]
    async fn reads_appload_empty_payload_packets() {
        let (a, b) = socketpair();
        let (_tx, mut rx) = start(a);
        appload_send(b, MSG_SYSTEM_NEW_COORDINATOR, b"1");
        appload_send(b, 1, b""); // HELLO from QML has no contents
        appload_send(b, 10, br#"{"entity_id":"light.a"}"#);
        assert_eq!(
            rx.recv().await.unwrap(),
            IpcMessage {
                msg_type: MSG_SYSTEM_NEW_COORDINATOR,
                contents: "1".into()
            }
        );
        assert_eq!(
            rx.recv().await.unwrap(),
            IpcMessage {
                msg_type: 1,
                contents: "".into()
            }
        );
        assert_eq!(rx.recv().await.unwrap().msg_type, 10);
        unsafe { libc::close(b) };
        assert_eq!(rx.recv().await.unwrap().msg_type, MSG_SYSTEM_TERMINATE);
    }

    #[tokio::test]
    async fn close_gives_terminate() {
        let (a, b) = socketpair();
        let (_tx_a, mut rx_a) = start(a);
        unsafe { libc::close(b) };
        assert_eq!(rx_a.recv().await.unwrap().msg_type, MSG_SYSTEM_TERMINATE);
    }
}
