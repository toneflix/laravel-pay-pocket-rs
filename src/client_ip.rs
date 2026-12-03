use std::net::IpAddr;

use laravel::http::{Next, Request, Response, middleware};

tokio::task_local! {
    static CLIENT_IP: IpAddr;
}

/// Records the request's client IP so the wallet logs written while handling it carry it.
#[middleware]
pub async fn capture_client_ip(request: Request, next: Next) -> Response {
    let ip = request.ip();

    CLIENT_IP.scope(ip, next.run(request)).await
}

/// The client IP of the request being handled, or `None` outside a request.
pub fn client_ip() -> Option<IpAddr> {
    CLIENT_IP.try_with(|ip| *ip).ok()
}

/// Run `work` as if it handled a request from `ip`, for queued jobs and commands that act for a
/// client.
pub async fn with_client_ip<T>(ip: IpAddr, work: impl Future<Output = T>) -> T {
    CLIENT_IP.scope(ip, work).await
}
