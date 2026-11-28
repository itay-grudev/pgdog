use std::time::Duration;

use tokio::time::timeout;

use crate::{
    backend::databases::{reload_from_existing, terminate_active_connections},
    expect_message,
    net::ErrorResponse,
};

use super::prelude::*;

/// A client that has sent nothing since a `RELOAD` is still on the pools
/// that `RELOAD` replaced. `FORCE_RELOAD` has to terminate it too.
#[tokio::test]
async fn test_force_reload_terminates_client_on_replaced_pools() {
    let mut client = SpawnedClient::new_default(Parameters::default()).await;

    for query in ["BEGIN", "SELECT 1"] {
        client.send(Query::new(query)).await;
        client.read_until('Z').await;
    }

    // RELOAD, then the part of FORCE_RELOAD that terminates clients.
    reload_from_existing().unwrap();
    terminate_active_connections();

    let message = timeout(Duration::from_secs(2), client.read())
        .await
        .expect("client was not terminated");
    let err = expect_message!(message, ErrorResponse);
    assert_eq!(err.code, "57P01");
    assert_eq!(
        err.message,
        "terminating connection due to administrator command"
    );

    timeout(Duration::from_secs(2), client.join())
        .await
        .expect("client loop did not exit");
}
