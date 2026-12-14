// SPDX-License-Identifier: MIT

use std::{
    io,
    task::{Context, Poll},
};

use crate::{Socket, SocketAddr};

/// Trait to support different async backends.
///
/// This trait is sealed and cannot be implemented outside this crate.
pub trait AsyncSocket: crate::sealed::Sealed + Sized {
    /// Access underlying [`Socket`]
    fn socket_ref(&self) -> &Socket;

    /// Wrap an existing netlink [`Socket`] and register it with the async
    /// backend.
    fn from_socket(socket: Socket) -> io::Result<Self>;

    /// Wrapper for [`Socket::new`]
    fn new(protocol: i32) -> io::Result<Self> {
        Self::from_socket(Socket::new(protocol)?)
    }

    /// Polling wrapper for [`Socket::send`]
    fn poll_send(
        &self,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>>;

    /// Polling wrapper for [`Socket::send_to`]
    fn poll_send_to(
        &self,
        cx: &mut Context<'_>,
        buf: &[u8],
        addr: &SocketAddr,
    ) -> Poll<io::Result<usize>>;

    /// Polling wrapper for [`Socket::recv`]
    ///
    /// Passes 0 for flags and returns the number of bytes read.
    fn poll_recv(
        &self,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>>;

    /// Polling wrapper for [`Socket::recv_from`]
    ///
    /// Passes 0 for flags and returns the number of bytes read along with the
    /// sender address.
    fn poll_recv_from(
        &self,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<(usize, SocketAddr)>>;

    /// Polling wrapper for [`Socket::recv_from_full`]
    ///
    /// Passes 0 for flags and returns the received data along with the sender
    /// address.
    fn poll_recv_from_full(
        &self,
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<(Vec<u8>, SocketAddr)>>;
}
