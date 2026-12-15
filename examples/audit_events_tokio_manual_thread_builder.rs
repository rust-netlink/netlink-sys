// SPDX-License-Identifier: MIT

/*
 * This example shows the mimimal manual tokio initialization required to be
 * able to use netlink.
 */

use netlink_sys::{AsyncSocket, TokioSocket};

#[cfg(not(target_os = "freebsd"))]
const NETLINK_ROUTE: i32 = libc::NETLINK_ROUTE;
#[cfg(target_os = "freebsd")]
const NETLINK_ROUTE: i32 = 0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_io()
        .build()?;

    let future = async {
        TokioSocket::new(NETLINK_ROUTE)?;
        Ok::<_, std::io::Error>(())
    };
    rt.handle().block_on(future)?;
    Ok(())
}
