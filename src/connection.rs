/*
   OxiRush
   Copyright 2025-2026 Valentin D'Emmanuele

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! An SCTP association that carries NGAP. It needs the feature `sctp` and Linux.
//!
//! A [`Connection`] sends and receives PDUs. It sets the payload protocol identifier and picks
//! the stream of each PDU ([`NGAPPDU::stream`]). It starts no task and no timer, and it does not
//! match responses with requests.
//!
//! The receive buffer of the kernel has about 200 KB by default. When a burst of the peer does not
//! fit, the peer can wait 1 s or more before it sends the rest again. Set the size with
//! [`set_recv_buffer_size`](sctp::SocketOptions::set_recv_buffer_size) before you connect or listen,
//! and pass the socket to [`Connection::new`] or [`Listener::new`].
//!
//! The NG-RAN node connects and the AMF listens (TS 38.412 §7).
//!
//! # Examples
//!
//! ```no_run
//! use oxirush_ngap::connection::{Connection, ConnectionError, Listener};
//! use oxirush_ngap::{NgapPduKind, build_ngap, ngap::*};
//!
//! // The gNB sends its setup request, and prints what the AMF sends
//! async fn gnb(request: NGAPPDU<'_>) -> Result<(), Box<dyn std::error::Error>> {
//!     let amf = Connection::connect("10.0.0.2:38412".parse()?).await?;
//!     amf.send(&request).await?;
//!     let mut octets = Vec::new();
//!     while let Some(pdu) = amf.recv(&mut octets).await? {
//!         println!("{pdu}");
//!     }
//!     Ok(())
//! }
//!
//! // The AMF gives each gNB to a task: an error of one gNB does not stop the others
//! async fn amf() -> Result<(), Box<dyn std::error::Error>> {
//!     let listener = Listener::bind("10.0.0.2:38412".parse()?)?;
//!     loop {
//!         let (gnb, address) = listener.accept().await?;
//!         tokio::spawn(async move {
//!             if let Err(error) = refuse(gnb).await {
//!                 eprintln!("{address}: {error}");
//!             }
//!         });
//!     }
//! }
//!
//! // Refuses the setup of one gNB, and reads until the gNB leaves
//! async fn refuse(gnb: Connection) -> Result<(), ConnectionError> {
//!     let mut octets = Vec::new();
//!     while let Some(pdu) = gnb.recv(&mut octets).await? {
//!         if pdu.kind() == NgapPduKind::NGSetupRequest {
//!             let refusal = build_ngap!(NGSetupFailure, Cause(CauseMisc::unknown_PLMN_or_SNPN))?;
//!             gnb.send(&refusal).await?;
//!         }
//!     }
//!     Ok(())
//! }
//! ```

use std::net::SocketAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU16, Ordering};
use std::{fmt, io, mem};

/// The SCTP sockets, in the version that this crate uses.
pub use oxirush_sctp as sctp;
use sctp::{
    AssocChangeState, ConnectedSocket, Event, Notification, NotificationOrData, SendOptions,
    Socket, SocketToAssociation,
};

use crate::ngap::NGAPPDU;
use crate::{Error, PPID, Sender};

/// An SCTP association that carries NGAP.
///
/// Share it in an `Arc` to send from one task and receive in another.
///
/// Keep calling [`recv`](Self::recv), also if you only send. After a restart of the peer, `recv`
/// learns the new number of streams. Until then, a PDU can go on a stream that no longer exists, and
/// is lost without an error.
///
/// If you drop it before you have received everything, messages that you sent can be lost. To wait
/// for the end of the association, call `into_socket().close(timeout)`.
#[derive(Debug)]
pub struct Connection {
    socket: ConnectedSocket,
    sender: Sender,
    // The number of streams to send on. It can change when the peer restarts.
    streams: AtomicU16,
    // The buffer of the last `send`, always empty: only its memory is used again.
    buffer: Mutex<Vec<u8>>,
}

impl Connection {
    /// Connects to the AMF at `address`. This side is the NG-RAN node.
    ///
    /// The association offers every address of the host to the AMF. To choose the local address, the
    /// number of streams or a timeout, connect an [`sctp::Socket`] and pass it to [`new`](Self::new).
    ///
    /// # Errors
    ///
    /// The errors of [`sctp::Socket::connect`], such as `ConnectionRefused`. An AMF that does not
    /// answer is a `TimedOut` after about 6 minutes.
    ///
    /// # Panics
    ///
    /// Panics outside a Tokio runtime with the I/O driver enabled.
    pub async fn connect(address: SocketAddr) -> io::Result<Self> {
        Self::new(socket(address)?.connect(address).await?, Sender::Ran)
    }

    /// Uses an association that you made. `sender` is this side.
    ///
    /// It turns on `SCTP_NODELAY` and the notifications of the association.
    ///
    /// # Errors
    ///
    /// Any error of the kernel when it sets an option.
    pub fn new(socket: ConnectedSocket, sender: Sender) -> io::Result<Self> {
        socket.options().set_nodelay(true)?;
        socket.options().subscribe_events(&[Event::Association])?;
        // An association that has ended has no status, but its messages can still be read. With
        // any number of streams, a send then fails with the error of the socket.
        let streams = (socket.status()).map_or(u16::MAX, |status| status.outstreams);
        Ok(Self {
            socket,
            sender,
            streams: streams.into(),
            buffer: Mutex::default(),
        })
    }

    /// Sends a PDU on its stream.
    ///
    /// It waits while the send buffer is full. If you drop the future before it completes, nothing
    /// is sent.
    ///
    /// # Errors
    ///
    /// - [`Pdu`](ConnectionError::Pdu): the PDU is of a UE, and the association has one stream only.
    ///   See [`NGAPPDU::stream`].
    /// - [`Io`](ConnectionError::Io): an error of [`ConnectedSocket::send`], such as `BrokenPipe`
    ///   after the end of the association.
    pub async fn send(&self, pdu: &NGAPPDU<'_>) -> Result<(), ConnectionError> {
        let stream = pdu.stream(self.sender, self.streams.load(Ordering::Relaxed))?;
        // Two sends at once: the second one finds no memory, and gets its own
        let mut octets =
            (self.buffer.try_lock()).map_or_else(|_| Vec::new(), |mut b| mem::take(&mut *b));
        pdu.encode_into(&mut octets)?;
        let options = SendOptions::new().stream(stream).ppid(PPID);
        let sent = self.socket.send(&octets, options).await;
        octets.clear();
        if let Ok(mut buffer) = self.buffer.try_lock() {
            *buffer = octets;
        }
        Ok(sent?)
    }

    /// Receives the next PDU. `None` means that the peer shut the association down.
    ///
    /// The message replaces the content of `octets`, and the PDU borrows from it. If you drop the
    /// future, no message is lost.
    ///
    /// # Errors
    ///
    /// The association goes on after these errors, and you can call `recv` again:
    ///
    /// - [`Pdu`](ConnectionError::Pdu): the message does not decode. It is in `octets`.
    /// - [`Ppid`](ConnectionError::Ppid): the message is of another protocol. It is in `octets`.
    /// - [`Restarted`](ConnectionError::Restarted): the peer started the association again.
    /// - [`Io`](ConnectionError::Io) with `InvalidData`: a message was longer than the limit of the
    ///   socket, 4 MiB by default, and was discarded.
    ///
    /// Any other `Io` error means that the association is lost, such as `ConnectionReset` when the
    /// peer aborted it and `TimedOut` when the peer no longer answers.
    pub async fn recv<'a>(
        &self,
        octets: &'a mut Vec<u8>,
    ) -> Result<Option<NGAPPDU<'a>>, ConnectionError> {
        loop {
            match self.socket.recv().await? {
                None => return Ok(None),
                Some(NotificationOrData::Data(message)) => {
                    *octets = message.payload;
                    if message.ppid != PPID {
                        return Err(ConnectionError::Ppid(message.ppid));
                    }
                    return Ok(Some(NGAPPDU::decode(octets)?));
                }
                Some(NotificationOrData::Notification(Notification::AssociationChange(change)))
                    if change.state == AssocChangeState::Restart =>
                {
                    (self.streams).store(change.outbound_streams, Ordering::Relaxed);
                    return Err(ConnectionError::Restarted);
                }
                // The next call of the socket tells the end of an association
                Some(NotificationOrData::Notification(_)) => {}
            }
        }
    }

    /// Returns the socket, for its addresses, status and options.
    pub fn socket(&self) -> &ConnectedSocket {
        &self.socket
    }

    /// Returns the socket itself. It is still subscribed to the notifications of the association.
    pub fn into_socket(self) -> ConnectedSocket {
        self.socket
    }
}

/// A socket of the AMF that accepts associations.
#[derive(Debug)]
pub struct Listener(sctp::Listener);

impl Listener {
    /// Listens at `address`. The port of the AMF is [`PORT`](crate::PORT).
    ///
    /// To listen at several addresses or to set options, pass an [`sctp::Listener`] to
    /// [`new`](Self::new).
    ///
    /// # Errors
    ///
    /// Any error of the kernel, such as `AddrInUse`. Without SCTP in the kernel, it is "Protocol not
    /// supported": run `modprobe sctp`.
    ///
    /// # Panics
    ///
    /// Panics outside a Tokio runtime with the I/O driver enabled.
    pub fn bind(address: SocketAddr) -> io::Result<Self> {
        let socket = socket(address)?;
        socket.bind(address)?;
        Ok(Self::new(socket.listen(128)?))
    }

    /// Uses a socket that you made.
    pub fn new(listener: sctp::Listener) -> Self {
        Self(listener)
    }

    /// Waits for the next NG-RAN node, and returns its association and its address. This side is the
    /// AMF.
    ///
    /// # Errors
    ///
    /// Any error of the kernel, such as too many open files. The listener still works, but the next
    /// call can fail at once: wait a moment before you call again.
    pub async fn accept(&self) -> io::Result<(Connection, SocketAddr)> {
        let (socket, address) = self.0.accept().await?;
        Ok((Connection::new(socket, Sender::Amf)?, address))
    }

    /// Returns the socket, for its addresses and options.
    pub fn socket(&self) -> &sctp::Listener {
        &self.0
    }
}

fn socket(address: SocketAddr) -> io::Result<Socket> {
    match address {
        SocketAddr::V4(_) => Socket::new_v4(SocketToAssociation::OneToOne),
        SocketAddr::V6(_) => Socket::new_v6(SocketToAssociation::OneToOne),
    }
}

/// An error of a [`Connection`].
#[derive(Debug)]
#[non_exhaustive]
pub enum ConnectionError {
    /// The socket failed.
    Io(io::Error),
    /// The received message does not decode, or the association has no stream for the PDU to send.
    Pdu(Error),
    /// The message has this payload protocol identifier, which is not [`PPID`].
    Ppid(u32),
    /// The peer started the association again. Messages that it had not received are lost.
    ///
    /// The peer can still have its UEs (TS 38.412 §7). A peer that lost them needs a new NG Setup.
    Restarted,
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Pdu(error) => error.fmt(f),
            Self::Ppid(ppid) => write!(
                f,
                "invalid payload protocol identifier: expected {PPID}, found {ppid}"
            ),
            Self::Restarted => f.write_str("the peer restarted the association"),
        }
    }
}

impl std::error::Error for ConnectionError {}

impl From<io::Error> for ConnectionError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<Error> for ConnectionError {
    fn from(error: Error) -> Self {
        Self::Pdu(error)
    }
}
